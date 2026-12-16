# Shared preflight for Rarog's harness wrappers, which drive Colosseum CLI
# (fastchess and weather-factory retired 2026-12-16, PLAN E.18.3).

$script:HarnessIsWindows = [Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT

# The Python every driver runs, so no tool runs on whatever `python` the PATH
# holds (maintainer decision 2026-11-30): an activated environment of any
# name or manager (VIRTUAL_ENV for venv and uv, CONDA_PREFIX for conda), else
# the repository's .venv. pyproject.toml states the interpreter and its
# packages. There is no fallback to the system interpreter.
function Get-RarogPython {
    $repoVenv = Join-Path (Split-Path $PSScriptRoot -Parent) ".venv"
    foreach ($root in @($env:VIRTUAL_ENV, $env:CONDA_PREFIX, $repoVenv)) {
        if (-not $root) { continue }
        foreach ($relative in @("Scripts\python.exe", "bin/python", "python.exe")) {
            $candidate = Join-Path $root $relative
            if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
        }
    }
    throw ("No Python environment for Rarog's tools. From the repository root: " +
           "py -3.15 -m venv .venv; .venv\Scripts\python -m pip install --group tools " +
           "(tools/README.md, Python), or activate an environment of your own.")
}

# datagen-v1 (adjudicated) and datagen-v3 (Syzygy truth at six men) ran on
# fastchess, retired 2026-12-16 (PLAN E.18.3); their corpora keep their manifests.
# datagen-v2: no adjudication (PROCESS.md "Adjudication", RAR-M17); datagen-v1 stays by name for its manifests.
function Get-DatagenProfileV2 {
    [pscustomobject]@{
        Name               = "datagen-v2"
        Adjudication       = $false
        ResignMoveCount    = $null
        ResignScore        = $null
        ResignTwoSided     = $false
        DrawMoveNumber     = $null
        DrawMoveCount      = $null
        DrawScore          = $null
    }
}

function Get-HarnessPhysicalCpus {
    if ($script:HarnessIsWindows) {
        if (-not ('RarogHarness.CpuTopology' -as [type])) {
            Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Linq;
using System.Runtime.InteropServices;

namespace RarogHarness {
    public sealed class CpuCore {
        public int Cpu { get; set; }
        public int EfficiencyClass { get; set; }
    }

    public static class CpuTopology {
        private const int RelationProcessorCore = 0;

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern bool GetLogicalProcessorInformationEx(
            int relationship, IntPtr buffer, ref uint returnedLength);

        public static CpuCore[] PhysicalCpus() {
            uint length = 0;
            GetLogicalProcessorInformationEx(RelationProcessorCore, IntPtr.Zero, ref length);
            if (length == 0) throw new Win32Exception(Marshal.GetLastWin32Error());

            IntPtr buffer = Marshal.AllocHGlobal((int)length);
            try {
                if (!GetLogicalProcessorInformationEx(RelationProcessorCore, buffer, ref length))
                    throw new Win32Exception(Marshal.GetLastWin32Error());

                var result = new List<CpuCore>();
                int offset = 0;
                int groupAffinitySize = IntPtr.Size + 8;
                while (offset < length) {
                    IntPtr entry = IntPtr.Add(buffer, offset);
                    int relationship = Marshal.ReadInt32(entry, 0);
                    int size = Marshal.ReadInt32(entry, 4);
                    if (size <= 0 || offset + size > length)
                        throw new InvalidOperationException("Invalid Windows CPU-topology record.");

                    if (relationship == RelationProcessorCore) {
                        int efficiencyClass = Marshal.ReadByte(entry, 9);
                        int groupCount = (ushort)Marshal.ReadInt16(entry, 30);
                        var logical = new List<int>();
                        for (int groupIndex = 0; groupIndex < groupCount; ++groupIndex) {
                            int gaOffset = 32 + groupIndex * groupAffinitySize;
                            ulong mask = IntPtr.Size == 8
                                ? unchecked((ulong)Marshal.ReadInt64(entry, gaOffset))
                                : unchecked((uint)Marshal.ReadInt32(entry, gaOffset));
                            int group = (ushort)Marshal.ReadInt16(entry, gaOffset + IntPtr.Size);
                            for (int bit = 0; bit < IntPtr.Size * 8; ++bit)
                                if ((mask & (1UL << bit)) != 0) logical.Add(group * 64 + bit);
                        }
                        if (logical.Count == 0)
                            throw new InvalidOperationException("A physical core has no logical processors.");
                        result.Add(new CpuCore {
                            Cpu = logical.Min(),
                            EfficiencyClass = efficiencyClass
                        });
                    }
                    offset += size;
                }

                return result
                    .OrderByDescending(c => c.EfficiencyClass)
                    .ThenBy(c => c.Cpu)
                    .ToArray();
            } finally {
                Marshal.FreeHGlobal(buffer);
            }
        }
    }
}
'@
        }
        return [RarogHarness.CpuTopology]::PhysicalCpus()
    }

    if (Get-Command lscpu -ErrorAction SilentlyContinue) {
        $seen = @{}
        $cores = foreach ($line in (& lscpu '-p=CPU,CORE,SOCKET' 2>$null)) {
            if (-not $line -or $line.StartsWith('#')) { continue }
            $cpu, $core, $socket = $line.Split(',')
            $key = "$socket,$core"
            if (-not $seen.ContainsKey($key)) {
                $seen[$key] = $true
                [pscustomobject]@{ Cpu = [int]$cpu; EfficiencyClass = 0 }
            }
        }
        return @($cores | Sort-Object Cpu)
    }

    return @(0..([Environment]::ProcessorCount - 1) |
        ForEach-Object { [pscustomobject]@{ Cpu = $_; EfficiencyClass = 0 } })
}

function Get-HarnessGameCpus {
    # The cores a TIMED game may be pinned to: every physical core except the
    # lowest-numbered one. Windows services most device interrupts and their
    # deferred procedure calls on CPU 0, so an engine pinned there inherits
    # stalls no other core sees. The reserve in Resolve-HarnessConcurrency
    # already leaves cores free; this makes one of them CPU 0 by construction
    # instead of whichever cores happen to sort last.
    $cores = @(Get-HarnessPhysicalCpus)
    if ($cores.Count -le 1) { return $cores }
    @($cores | Sort-Object Cpu | Select-Object -Skip 1)
}

function Get-PhysicalCoreCount {
    $count = @(Get-HarnessPhysicalCpus).Count
    if (-not $count -or $count -lt 1) { $count = 1 }
    [int]$count
}

function Resolve-HarnessConcurrency {
    # `ThreadsPerGame` generalises this past the 1-thread assumption.
    # Each concurrent game needs `ThreadsPerGame` physical cores, so the core
    # budget is divided, not handed out one game per core. At Threads=1 the
    # arithmetic is identical to before, so 1-thread runs are unaffected.
    # `AllowOversubscribe` is for NODE-LIMITED work only, and datagen is the
    # only caller that qualifies. The physical-core ceiling exists because a
    # TIMED game mismeasures under contention -- that is the whole affinity and
    # forfeit story, RAR-M14 included. A `go nodes` search has no such exposure:
    # it plays identical moves however slowly it runs, so contention costs wall
    # time and changes nothing else. Holding datagen to 14 of 32 logical
    # processors therefore threw away throughput for a hazard it does not have.
    param([int]$Requested, [int]$ReservePhysicalCores = 2, [int]$ThreadsPerGame = 1,
          [switch]$AllowOversubscribe)

    if ($ThreadsPerGame -lt 1) { throw "ThreadsPerGame must be >= 1 (got $ThreadsPerGame)." }
    $physical = Get-PhysicalCoreCount
    # A timed game is never pinned to CPU 0 (Get-HarnessGameCpus), so the timed
    # ceiling is the game-core count, one less than the physical count.
    $ceiling = if ($AllowOversubscribe) { [Environment]::ProcessorCount } else { @(Get-HarnessGameCpus).Count }
    $budgetBase = if ($AllowOversubscribe) { $ceiling } else { $physical }
    $budget = [Math]::Max(1, $budgetBase - $ReservePhysicalCores)
    $recommended = [Math]::Max(1, [Math]::Floor($budget / $ThreadsPerGame))
    $resolved = if ($Requested -gt 0) { $Requested } else { $recommended }
    $needed = $resolved * $ThreadsPerGame
    if ($needed -gt $ceiling) {
        $kind = if ($AllowOversubscribe) { "logical processors" } else { "game cores (physical cores except CPU 0)" }
        throw ("Concurrency $resolved x Threads $ThreadsPerGame = $needed, " +
               "which exceeds the detected $ceiling $kind.")
    }
    [pscustomobject]@{
        Concurrency   = [int]$resolved
        PhysicalCores = [int]$physical
        CoresUsed     = [int]$needed
        ThreadsPerGame = [int]$ThreadsPerGame
        AutoSelected  = ($Requested -le 0)
    }
}

function New-HarnessSeed {
    param([int]$Requested)
    if ($Requested -ne 0) { return $Requested }
    Get-Random -Minimum 1 -Maximum ([int]::MaxValue)
}

function Get-HarnessSha256 {
    param([Parameter(Mandatory)][string]$Path)
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}

function Get-EngineUciText {
    # The engine's answer to `uci`, through `uciok`.
    param(
        [Parameter(Mandatory)][string]$Path,
        [int]$TimeoutMs = 15000
    )

    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Engine not found: $Path"
    }

    $full = (Resolve-Path -LiteralPath $Path).Path
    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName               = $full
    $psi.WorkingDirectory       = Split-Path -Parent $full
    $psi.RedirectStandardInput  = $true
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError  = $true
    $psi.UseShellExecute        = $false

    $proc = [System.Diagnostics.Process]::Start($psi)
    $text = ""
    try {
        # Read asynchronously before writing. Otherwise a verbose engine can
        # fill the stdout pipe while WaitForExit waits for a process that can
        # no longer make progress.
        $stdout = $proc.StandardOutput.ReadToEndAsync()
        $stderr = $proc.StandardError.ReadToEndAsync()
        $proc.StandardInput.WriteLine("uci")
        $proc.StandardInput.WriteLine("quit")
        $proc.StandardInput.Close()
        if (-not $proc.WaitForExit($TimeoutMs)) {
            throw "Engine '$Path' did not answer 'uci' within ${TimeoutMs} ms."
        }
        $text = $stdout.Result
        $errorText = $stderr.Result
        if ($proc.ExitCode -ne 0) {
            throw "Engine '$Path' exited $($proc.ExitCode) during UCI discovery: $errorText"
        }
    } finally {
        if (-not $proc.HasExited) { $proc.Kill($true) }
        $proc.Dispose()
    }

    if ($text -notmatch '(?m)^\s*uciok\s*$') {
        throw "Engine '$Path' did not emit 'uciok'; it is not a working UCI engine."
    }
    $text
}

function Get-EngineIdName {
    # The name an engine gives itself, the identity a foreign arm has.
    param([Parameter(Mandatory)][string]$Path)
    $match = [regex]::Match((Get-EngineUciText -Path $Path), '(?m)^\s*id\s+name\s+(?<name>.+?)\s*$')
    if (-not $match.Success) { throw "Engine '$Path' gave no 'id name' in its answer to 'uci'." }
    $match.Groups['name'].Value
}

function Get-EngineUciOptions {
    param(
        [Parameter(Mandatory)][string]$Path,
        [int]$TimeoutMs = 15000,
        [switch]$Detailed
    )

    $text = Get-EngineUciText -Path $Path -TimeoutMs $TimeoutMs
    $options = [System.Collections.Generic.List[object]]::new()
    foreach ($line in ($text -split "`r?`n")) {
        $match = [regex]::Match($line, '^\s*option\s+name\s+(?<name>.+?)\s+type\s+(?<type>\S+)(?<tail>.*)$')
        if (-not $match.Success) { continue }
        $tail = $match.Groups['tail'].Value
        $defaultMatch = [regex]::Match($tail, '(?:^|\s)default\s+(?<value>\S+)')
        $minMatch = [regex]::Match($tail, '(?:^|\s)min\s+(?<value>-?\d+)')
        $maxMatch = [regex]::Match($tail, '(?:^|\s)max\s+(?<value>-?\d+)')
        $options.Add([pscustomobject]@{
            Name    = $match.Groups['name'].Value.Trim()
            Type    = $match.Groups['type'].Value
            Default = if ($defaultMatch.Success) { $defaultMatch.Groups['value'].Value } else { $null }
            Min     = if ($minMatch.Success) { [int64]$minMatch.Groups['value'].Value } else { $null }
            Max     = if ($maxMatch.Success) { [int64]$maxMatch.Groups['value'].Value } else { $null }
            Raw     = $line.Trim()
        })
    }
    if ($Detailed) { $options.ToArray(); return }
    $options.Name
}

function Test-EngineSupportsOption {
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string]$Name
    )

    $normalize = { param($value) ($value -replace '\s+', ' ').Trim().ToLowerInvariant() }
    $target = & $normalize $Name
    foreach ($advertised in (Get-EngineUciOptions -Path $Path)) {
        if ((& $normalize $advertised) -eq $target) { return $true }
    }
    $false
}

function Write-JsonAtomic {
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][object]$Value,
        [int]$Depth = 8
    )

    $temporary = "$Path.tmp"
    try {
        $Value | ConvertTo-Json -Depth $Depth |
            Set-Content -LiteralPath $temporary -Encoding utf8
        Move-Item -LiteralPath $temporary -Destination $Path -Force
    } finally {
        if (Test-Path -LiteralPath $temporary) {
            Remove-Item -LiteralPath $temporary -Force
        }
    }
}

# ─── Guards shared by every game-playing instrument ────────────────────────
# One implementation each, so `colosseum.ps1` and `datagen.ps1` cannot drift
# into disagreeing about what a measurable binary is. Each function keeps the
# refusal that produced it.

function Get-HarnessBusyProcess {
    # Processes whose presence makes a timed measurement meaningless: another
    # engine, another runner, or a compiler competing for the same cores. The
    # current process is excluded so a wrapper never reports itself.
    #
    # `colosseum-cli` is here; the `colosseum` desktop application is NOT. An
    # open window is not a measurement, and refusing for it would teach the
    # operator to pass -AllowBusyHost out of habit, which is worse than not
    # checking. A tournament the application is actually running shows up as its
    # engine children, which these patterns do catch.
    $patterns = @(
        'rarog*', 'fastchess*', 'colosseum-cli*', 'cutechess*',
        'stockfish*', 'basilisk*', 'reckless*', 'cargo*', 'rustc*',
        # nps_build_pool.ps1's copies are named <tier>-<n>.exe, not rarog*.
        'pext-[0-9]*', 'avx2-[0-9]*', 'x86-64-[0-9]*', 'base-[0-9]*'
    )
    $self = $PID
    @(Get-Process -ErrorAction SilentlyContinue | Where-Object {
        if ($_.Id -eq $self) { return $false }
        $name = $_.ProcessName.ToLowerInvariant()
        foreach ($pattern in $patterns) { if ($name -like $pattern) { return $true } }
        $false
    })
}

function Get-HarnessHostBusyPercent {
    # The host's load, read by the pinned runner: Colosseum CLI 0.6.0's
    # `host-load` reads each logical CPU's busy share in 500 ms intervals over
    # the window, the reading every run of it records for its game CPUs. The
    # figure is the mean over every logical CPU, as a percentage of the whole
    # machine. Read after a settle pause, so the caller's own start-up is not
    # in it. Retired 2026-12-16 (PLAN E.18.3): Rarog's own GetSystemTimes
    # reading, which this replaces.
    param(
        [double]$WindowSeconds = 3.0,
        [double]$SettleSeconds = 1.0,
        [string]$CliPath = (Join-Path $PSScriptRoot "bin\colosseum-cli.exe"),
        [string]$PinPath = (Join-Path $PSScriptRoot "colosseum\colosseum.pin.json")
    )

    if (-not $script:HarnessIsWindows) { return $null }
    $cli = Assert-ColosseumCli -Path $CliPath -PinPath $PinPath -Quiet
    Start-Sleep -Milliseconds ([int](1000 * $SettleSeconds))
    $text = & $cli.Path host-load --json --window "$WindowSeconds" 2>$null
    if ($LASTEXITCODE -ne 0) { throw "colosseum-cli host-load exited $LASTEXITCODE." }
    $cpus = @((($text -join "`n") | ConvertFrom-Json).report.cpus)
    # A report with no CPU is a broken reading, never an idle host.
    if ($cpus.Count -eq 0) { throw "colosseum-cli host-load reported no CPU; the host's load is unread." }
    100.0 * ($cpus | Measure-Object -Property mean -Average).Average
}

function Assert-HarnessHostIdle {
    # docs/rules/measurement.md: measure only on an idle host; if the machine is
    # busy, stop and ask rather than measure. RAR-M48's first pool was discarded
    # for exactly this, and until now the rule lived only in prose — an operator
    # could start a gate on a loaded box and nothing would say so.
    param(
        [double]$MaxBusyPercent = 15,
        [switch]$Allow,
        [switch]$Quiet,
        [string]$CliPath = (Join-Path $PSScriptRoot "bin\colosseum-cli.exe"),
        [string]$PinPath = (Join-Path $PSScriptRoot "colosseum\colosseum.pin.json")
    )

    $busy = @(Get-HarnessBusyProcess)
    $percent = Get-HarnessHostBusyPercent -CliPath $CliPath -PinPath $PinPath
    $reasons = @()
    if ($busy.Count -gt 0) {
        $listed = ($busy | ForEach-Object { "$($_.ProcessName) ($($_.Id))" }) -join ', '
        $reasons += "engine, harness or build processes are running: $listed"
    }
    if ($null -ne $percent -and $percent -gt $MaxBusyPercent) {
        $reasons += ("host CPU is {0:N0}%, over the {1:N0}% ceiling" -f $percent, $MaxBusyPercent)
    }

    $state = [pscustomobject]@{
        BusyPercent   = $percent
        BusyProcesses = @($busy | ForEach-Object { "$($_.ProcessName):$($_.Id)" })
        Reasons       = $reasons
        # A waiver only counts when something was actually waived, so a manifest
        # never claims a busy host that was not there.
        Waived        = ([bool]$Allow -and $reasons.Count -gt 0)
    }

    if ($reasons.Count -eq 0) {
        if (-not $Quiet) {
            Write-Host ("  Host idle: {0} (no engine, harness or build process)" -f
                $(if ($null -eq $percent) { "CPU unreadable" } else { "{0:N0}% CPU" -f $percent }))
        }
        return $state
    }
    if ($Allow) {
        Write-Warning ("HOST NOT IDLE and the check was waived: " + ($reasons -join '; ') +
            ". The result carries this in its manifest and is not comparable with an idle-host run.")
        return $state
    }
    throw ("HOST NOT IDLE - " + ($reasons -join '; ') + ".`n" +
           "A timed game measures the host as much as the engine. Stop the other work and " +
           "re-run, or pass -AllowBusyHost and say why in the registration.")
}

function Assert-AdvertisedOptions {
    # fastchess only WARNS about an option an engine does not expose and then
    # plays the whole match at the DEFAULT — a completed run that measured
    # something else. Refuse instead (PROCESS.md, "Matched ablation", rule 0).
    param([object[]]$Advertised, [string[]]$Wanted, [string]$Label)

    if (-not $Wanted -or @($Wanted).Count -eq 0) { return }
    $normalize = { param($value) ($value -replace '\s+', ' ').Trim().ToLowerInvariant() }
    $have = @($Advertised | ForEach-Object { & $normalize $_.Name })
    $missing = @($Wanted | Where-Object { $_ } |
        ForEach-Object { ($_ -split '=', 2)[0] } |
        Where-Object { $have -notcontains (& $normalize $_) })
    if ($missing.Count -gt 0) {
        throw ("$Label does not advertise: $($missing -join ', '). Rebuild it before measuring; " +
               "the runner would otherwise play the match at default values.")
    }
}

function Assert-EngineProvenance {
    # The sidecar `build_test.ps1` writes beside every test binary is the only
    # thing that binds a measurement to a revision, a compiler and a bench.
    # Every check here exists because its absence once produced a wrong number.
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string]$Label,
        [ValidateSet("gate", "tune")][string]$Kind = "gate",
        [switch]$RequireManifest,
        [switch]$RequireBinaryHash,
        [switch]$AllowDirtyTree,
        [string]$ExpectRevision = ""
    )

    $manifestPath = [System.IO.Path]::ChangeExtension($Path, ".json")
    if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
        if ($RequireManifest) {
            throw "Missing engine manifest: $manifestPath. Rebuild with tools/build_test.ps1."
        }
        Write-Host "NOTE: no manifest next to $(Split-Path $Path -Leaf) (pre-9.7 build) — result will lack provenance for $Label." -ForegroundColor Yellow
        return $null
    }

    $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($manifest.engine -and $manifest.engine -ne (Split-Path $Path -Leaf)) {
        throw "Manifest for $Label names '$($manifest.engine)', not the selected binary."
    }
    if ($manifest.binary_sha256) {
        $actual = Get-HarnessSha256 $Path
        if ($actual -ne $manifest.binary_sha256) {
            throw ("PROVENANCE MISMATCH - sidecar does not describe the selected binary.`n" +
                   "  Engine:  $Label`n  Actual:  $actual`n" +
                   "  Sidecar: $($manifest.binary_sha256)`nRebuild with tools/build_test.ps1.")
        }
    } elseif ($RequireBinaryHash) {
        throw "Manifest for $Label is not bound to a binary SHA-256; rebuild with tools/build_test.ps1."
    } else {
        Write-Warning "Legacy manifest for $Label is not bound to its binary SHA-256."
    }
    if ($manifest.verification -and $manifest.verification -ne "bench") {
        throw "Manifest for $Label records '$($manifest.verification)', not bench verification."
    }
    if ($Kind -eq "gate" -and $manifest.flavor -like "*-tune") {
        throw "Manifest for $Label is a tune build; rebuild a PGO gate binary."
    }
    if ($Kind -eq "tune" -and $manifest.flavor -notlike "*-tune") {
        throw "A tune requires a tune build manifest; $Label's flavor is '$($manifest.flavor)'."
    }
    # A dirty tree is a REFUSAL, not a warning. docs/rules/evidence.md says a
    # ledger row must reproduce its artifact without the branch it came from,
    # and a binary built from uncommitted changes cannot, by construction.
    if ($manifest.git_dirty -and -not $AllowDirtyTree) {
        throw ("DIRTY TREE - $Label was built from uncommitted changes at " +
               "$($manifest.git_sha), so this result cannot be reproduced " +
               "from git alone.`nCommit the change and rebuild with " +
               "tools/build_test.ps1, or pass -AllowDirtyTree and say why in " +
               "the EXPERIMENTS.md registration.")
    }
    if ($manifest.git_dirty) {
        Write-Warning ("$Label was built from a DIRTY tree and -AllowDirtyTree " +
                       "was passed. This result is not reproducible from git.")
    }
    if ($manifest.git_sha -and $ExpectRevision -and $manifest.git_sha -notlike "$ExpectRevision*") {
        throw ("WRONG REVISION - $Label was built at $($manifest.git_sha), " +
               "not the expected $ExpectRevision.`nA gate that measures a " +
               "different revision than the one it registers is not evidence " +
               "for that revision.")
    }
    $manifest
}

function Assert-EngineArmEquality {
    # The compiler-equality guard is the toolchain-pin analogue for BINARIES,
    # and no null pair can see what it catches: a null runs ONE binary against
    # itself, so both sides always share a compiler. The 1.97.0 -> 1.97.1 split
    # of 2026-07-19 folded a per-binary constant into three unrelated gates.
    param(
        [Parameter(Mandatory)][hashtable]$Manifests,
        [Parameter(Mandatory)][string]$LabelA,
        [Parameter(Mandatory)][string]$LabelB,
        [switch]$Quiet
    )

    foreach ($label in @($LabelA, $LabelB)) {
        if (-not $Manifests.ContainsKey($label) -or $null -eq $Manifests[$label]) {
            Write-Warning ("No manifest for $label - compiler equality NOT checkable. " +
                "Rebuild it with tools/build_test.ps1 before trusting a small verdict.")
            return
        }
    }

    $flavorA = $Manifests[$LabelA].flavor
    $flavorB = $Manifests[$LabelB].flavor
    if ($flavorA -and $flavorB -and $flavorA -ne $flavorB) {
        throw ("BUILD FLAVOR MISMATCH - both sides must use the same target/PGO contract.`n" +
               "  $LabelA : $flavorA`n  $LabelB : $flavorB")
    }
    if ($flavorA -and $flavorB -and -not $Quiet) { Write-Host "  Build flavor equality OK: $flavorA" }

    $compilerA = $Manifests[$LabelA].rustc
    $compilerB = $Manifests[$LabelB].rustc
    if ($compilerA -ne $compilerB) {
        throw ("COMPILER MISMATCH - this match would measure the compiler, not the change.`n" +
               "  $LabelA : $compilerA`n  $LabelB : $compilerB`n" +
               "Rebuild BOTH engines with the pinned toolchain (rust-toolchain.toml) " +
               "via tools/build_test.ps1, then re-run.")
    }
    if (-not $Quiet) { Write-Host "  Compiler equality OK: $compilerA" }
}

function Assert-TuneSurface {
    # A tune surface is only meaningful against the binary that will run it:
    # every coordinate must exist, be a spin, start at the engine's own default,
    # stay inside the engine's range, and still perturb by at least half a unit
    # at the registered horizon — a step-1 integer knob goes dead after ~894
    # iterations and tunes nothing while looking healthy. A rule 7c tune plays
    # the converter's graded perturbation (two steps where the seed has the
    # room, never under one), so -Rule7c checks that; otherwise one step.
    param(
        [Parameter(Mandatory)][object[]]$Advertised,
        [Parameter(Mandatory)][object]$Surface,
        [Parameter(Mandatory)][int]$Iterations,
        [Parameter(Mandatory)][string]$Label,
        [object]$Fixed = $null,
        [double]$Gamma = 0.102,
        [switch]$Rule7c
    )

    $normalize = { param($value) ($value -replace '\s+', ' ').Trim().ToLowerInvariant() }
    $advertisedNames = @($Advertised | ForEach-Object { & $normalize $_.Name })
    $tuned = @($Surface.PSObject.Properties.Name)
    if ($tuned.Count -eq 0) { throw "$Label's surface declares no parameters." }

    $missing = @($tuned | Where-Object { $advertisedNames -notcontains (& $normalize $_) })
    if ($missing.Count -gt 0) {
        throw ("$Label does not advertise: $($missing -join ', '). " +
               "SPSA cannot tune an option the selected binary does not expose.")
    }

    foreach ($parameter in $Surface.PSObject.Properties) {
        $declaration = $Advertised | Where-Object {
            (& $normalize $_.Name) -eq (& $normalize $parameter.Name)
        } | Select-Object -First 1
        if ($declaration.Type -ne 'spin') {
            throw "$($parameter.Name) is advertised as '$($declaration.Type)', not a spin option."
        }
        $value = [int64]$parameter.Value.value
        $minimum = [int64]$parameter.Value.min_value
        $maximum = [int64]$parameter.Value.max_value
        $step = [double]$parameter.Value.step
        if ($value -ne [int64]$declaration.Default -or $minimum -lt $declaration.Min -or
            $maximum -gt $declaration.Max -or $minimum -ge $maximum -or
            $value -lt $minimum -or $value -gt $maximum -or $step -le 0) {
            throw ("Invalid SPSA declaration for $($parameter.Name): config value=$value " +
                   "range=[$minimum,$maximum] step=$step; engine default=$($declaration.Default) " +
                   "range=[$($declaration.Min),$($declaration.Max)].")
        }
        $steps = 1.0
        if ($Rule7c) {
            $room = [Math]::Min($value - $minimum, $maximum - $value) / $step
            $steps = [Math]::Min(2.0, [Math]::Max(1.0, $room))
        }
        $endPerturbation = $steps * $step / [Math]::Pow($Iterations, $Gamma)
        if ($endPerturbation -lt 0.5) {
            throw "$($parameter.Name) perturbation rounds to zero before iteration $Iterations (end=$endPerturbation)."
        }
    }

    if ($Fixed) {
        foreach ($option in $Fixed.PSObject.Properties) {
            if ($advertisedNames -notcontains (& $normalize $option.Name)) {
                throw "$Label does not advertise fixed option '$($option.Name)'."
            }
        }
    }

    $tuned
}
function Get-ColosseumPin {
    # One file names the runner: its source revision and the SHA-256 that is
    # actually enforced. Re-pinning to another published release is an edit
    # to the pin file and to nothing else.
    param([Parameter(Mandatory)][string]$PinPath)

    if (-not (Test-Path -LiteralPath $PinPath -PathType Leaf)) {
        throw "Colosseum pin not found: $PinPath"
    }
    $pin = Get-Content -LiteralPath $PinPath -Raw | ConvertFrom-Json
    foreach ($field in @('revision', 'sha256')) {
        if (-not $pin.$field) { throw "$PinPath declares no '$field'." }
    }
    if ($pin.sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        throw "$PinPath declares a malformed SHA-256: '$($pin.sha256)'."
    }
    $pin
}

function Assert-ColosseumCli {
    # A harness binary that is not the pinned one is a silent instrument change:
    # the run completes, reports plausible numbers, and the ledger row names a
    # runner that never played the games. Refuse on any hash difference.
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string]$PinPath,
        [switch]$Quiet
    )

    $pin = Get-ColosseumPin -PinPath $PinPath
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw ("Colosseum CLI not found at '$Path'. Run ./tools/setup_tools.ps1 to stage the " +
               "build pinned at $($pin.revision).")
    }
    $full = (Resolve-Path -LiteralPath $Path).Path
    $sha = Get-HarnessSha256 $full
    if ($sha -ne $pin.sha256) {
        throw ("COLOSSEUM PIN MISMATCH - the staged runner is not the pinned build.`n" +
               "  Staged: $sha`n  Pinned: $($pin.sha256)  (revision $($pin.revision))`n" +
               "Re-stage with ./tools/setup_tools.ps1, or change the pin deliberately in " +
               "$PinPath and say so in the registration.")
    }
    $version = "$(& $full --version 2>&1 | Select-Object -First 1)".Trim()
    if ($pin.version -and $version -ne $pin.version) {
        throw "Colosseum CLI reports '$version' but $PinPath pins '$($pin.version)'."
    }
    if (-not $Quiet) {
        Write-Host "  Runner pinned OK: $version, $($sha.Substring(0, 8))... at $($pin.revision.Substring(0, 7))"
    }
    [pscustomobject]@{
        Path    = $full
        Sha256  = $sha
        Version = $version
        Pin     = $pin
    }
}

function Get-ColosseumRunStatus {
    # The runner's documented machine view of a run directory: its record, the
    # newest valid checkpoint's aggregates and the journal behind them. The
    # progress text is for people and has changed shape between builds.
    param([Parameter(Mandatory)][string]$CliPath, [Parameter(Mandatory)][string]$Dir)

    $text = & $CliPath status $Dir --json 2>$null
    $exit = $LASTEXITCODE
    if ($exit -ne 0) {
        throw "colosseum-cli status exited $exit on $Dir; a run that cannot be read is not accepted."
    }
    try { ($text -join "`n") | ConvertFrom-Json }
    catch { throw "colosseum-cli status on $Dir did not return JSON: $($text -join ' ')" }
}

function Resolve-ColosseumExit {
    # Colosseum's exit codes are per command and carry the verdict (docs/cli):
    # an SPRT's H0 exits 1 and a cap stop 4, so a non-zero exit is not a
    # failure. An outcome is a finished run whose games still have to pass the
    # fault and recount checks; anything else ends the wrapper.
    param([Parameter(Mandatory)][string]$Mode, [Parameter(Mandatory)][int]$ExitCode)

    $outcomes = switch ($Mode) {
        "sprt"      { @{ 0 = "H1 accepted"; 1 = "H0 accepted"; 4 = "cap reached, inconclusive" } }
        "calibrate" { @{ 0 = "pass"; 1 = "fail"; 4 = "inconclusive" } }
        default     { @{ 0 = "completed" } }
    }
    $invalid = if ($Mode -in @("sprt", "calibrate", "spsa")) { 5 } else { 1 }
    if ($outcomes.ContainsKey($ExitCode)) { return [pscustomobject]@{ Kind = "outcome"; Verdict = $outcomes[$ExitCode] } }
    $kind = switch ($ExitCode) {
        $invalid { "invalid" }
        6        { "cancelled" }
        2        { "refused" }
        default  { "error" }
    }
    [pscustomobject]@{ Kind = $kind; Verdict = $null }
}

function Get-ColosseumRunFaults {
    # Fault counts from the status view's checkpoint. A match, SPRT, calibration
    # or tune counts per side, each side's engine faults including its time
    # losses; a tournament counts engine faults without a time split. Anything
    # else is refused: a guard that cannot read its input must not pass the run.
    param([Parameter(Mandatory)][object]$Status)

    $checkpoint = $Status.durable.checkpoint
    if ($null -eq $checkpoint) {
        throw "FAULT COUNTERS UNREADABLE - the run's status carries no checkpoint, so its faults are unknown."
    }
    # Look fields up by name: a caller under Set-StrictMode throws on reading a
    # property the object lacks, and each command's checkpoint lacks the other's.
    $field = { param($Object, $Name) $p = $Object.PSObject.Properties[$Name]; if ($p) { $p.Value } }
    $faults = & $field $checkpoint 'faults'
    if ($null -ne $faults) {
        foreach ($name in @('engine_a', 'engine_b', 'time_losses_a', 'time_losses_b', 'infrastructure')) {
            if ($null -eq (& $field $faults $name)) {
                throw "FAULT COUNTERS UNREADABLE - the checkpoint's faults lack '$name'."
            }
        }
        $timeLosses = [int]$faults.time_losses_a + [int]$faults.time_losses_b
        $other = ([int]$faults.engine_a - [int]$faults.time_losses_a) +
                 ([int]$faults.engine_b - [int]$faults.time_losses_b) + [int]$faults.infrastructure
        return [pscustomobject]@{ Split = $true; TimeLosses = $timeLosses; Other = $other }
    }
    $engineFaults = & $field $checkpoint 'engine_faults'
    if ($null -ne $engineFaults) {
        return [pscustomobject]@{ Split = $false; TimeLosses = $null; Other = [int]$engineFaults }
    }
    throw "FAULT COUNTERS UNREADABLE - the checkpoint carries neither per-side faults nor an engine-fault count."
}

function Assert-ColosseumRunFaults {
    # Zero tolerance for a crash, a dropped engine or an illegal move; a rate
    # ceiling for time losses, because a small background rate is a property of
    # running fourteen concurrent games, not of the candidate (RAR-M14, RAR-E06).
    param(
        [Parameter(Mandatory)][object]$Status,
        [Parameter(Mandatory)][int]$ScoredGames,
        [Parameter(Mandatory)][double]$TimeLossRateCeiling,
        [string]$Dir = ""
    )

    $faults = Get-ColosseumRunFaults -Status $Status
    if (-not $faults.Split) {
        if ($faults.Other -gt 0) {
            throw ("The run recorded $($faults.Other) engine fault(s) and this runner mode does not " +
                   "separate time losses from crashes, illegal moves or dropped engines. The result " +
                   "is not accepted until they are read by hand. See $Dir.")
        }
        return $faults
    }
    if ($faults.Other -gt 0) {
        throw ("The run recorded $($faults.Other) non-time engine fault(s) - a crash, an illegal move or a " +
               "dropped engine is never normal on this harness. The result is invalid. See $Dir.")
    }
    if ($faults.TimeLosses -gt 0) {
        if ($ScoredGames -le 0) {
            throw "The run recorded $($faults.TimeLosses) time loss(es) and no scored game. See $Dir."
        }
        $rate = 100.0 * $faults.TimeLosses / $ScoredGames
        if ($rate -gt $TimeLossRateCeiling) {
            throw ("Time-loss rate {0:N3}% ({1}/{2}) exceeds the {3}% ceiling; the run is invalid. See {4}." `
                -f $rate, $faults.TimeLosses, $ScoredGames, $TimeLossRateCeiling, $Dir)
        }
        Write-Host ("  Time losses: {0}/{1} = {2:N3}% (under the {3}% ceiling; recorded, not fatal)" `
            -f $faults.TimeLosses, $ScoredGames, $rate, $TimeLossRateCeiling) -ForegroundColor Yellow
    }
    $faults
}

function Format-HarnessInvariant {
    # Manifest figures are written with '.' decimals whatever the host's
    # culture, so a reader in another locale parses the same number.
    param([Parameter(Mandatory)][string]$Format, [object[]]$Values)
    [string]::Format([System.Globalization.CultureInfo]::InvariantCulture, $Format, $Values)
}

function Format-ColosseumResults {
    # What the runner reports at the end of a run beyond its statistics
    # (run-record schema 6, CLI 0.4.0): each engine's games by colour, how the
    # counted games ended, faults and time losses by engine, each engine's
    # search, and a tournament's pairs and standings. The manifest quotes them,
    # so a ledger row cites the runner's own figures and nobody re-derives them
    # from games.pgn. Since CLI 0.5.0 each side's search is its own line even
    # when both carry one name, which the runner then reports as `name (A)`
    # and `name (B)`; under 0.4.0 such sides shared one line.
    param([Parameter(Mandatory)][object]$Record)

    $results = $Record.results
    if (-not $results) {
        return @("results:          not in this run record (schema $($Record.schema_version))")
    }
    $lines = [System.Collections.Generic.List[string]]::new()
    $side = {
        param($s)
        Format-HarnessInvariant "{0} W / {1} D / {2} L of {3} ({4:0.0}%)" `
            @($s.wins, $s.draws, $s.losses, $s.games, (100.0 * [double]$s.score))
    }
    $counts = {
        param($map)
        if (-not $map) { return "none" }
        $parts = @($map.PSObject.Properties | ForEach-Object { "$($_.Name) $($_.Value)" })
        if ($parts.Count -eq 0) { "none" } else { $parts -join ', ' }
    }

    foreach ($engine in @($results.by_colour)) {
        if (-not $engine) { continue }
        $lines.Add("by_colour:        $($engine.engine): White $(& $side $engine.as_white); Black $(& $side $engine.as_black)")
    }
    if ($results.terminations) {
        $lines.Add("terminations:     $(& $counts $results.terminations.overall)")
    }
    if ($results.faults) {
        $losses = @($results.faults.time_losses | ForEach-Object { "$($_.engine) $($_.games)" })
        $lines.Add("time_losses:      $(if ($losses.Count -gt 0) { $losses -join ', ' } else { 'none' })")
        $groups = @($results.faults.faults | ForEach-Object {
            "$($_.engine) $($_.kind) in $($_.phase), $($_.termination), scored $($_.scored_as): $($_.games)"
        })
        $lines.Add("engine_faults:    $(if ($groups.Count -gt 0) { $groups -join '; ' } else { 'none' })")
        $lines.Add("infra_faults:     $($results.faults.infrastructure_faults)")
    }
    foreach ($engine in @($results.telemetry.engines)) {
        if (-not $engine) { continue }
        $parts = [System.Collections.Generic.List[string]]::new()
        if ($engine.depth.status -eq 'available') {
            $parts.Add((Format-HarnessInvariant "depth {0:0.00} mean" @($engine.depth.mean)))
        }
        if ($engine.non_mate_depth.status -eq 'available') {
            $parts.Add((Format-HarnessInvariant "non-mate depth {0:0.00} over {1} moves" `
                @($engine.non_mate_depth.mean, $engine.non_mate_depth.samples)))
        }
        if ($engine.nodes.status -eq 'available') {
            $parts.Add((Format-HarnessInvariant "{0:0} nodes a move" @($engine.nodes.mean)))
        }
        if ($engine.elapsed_seconds.status -eq 'available') {
            $parts.Add((Format-HarnessInvariant "{0:0.0} ms a move" @(1000.0 * [double]$engine.elapsed_seconds.mean)))
        }
        if ($null -ne $engine.nodes_per_second) {
            $parts.Add((Format-HarnessInvariant "{0:0} nps" @($engine.nodes_per_second)))
        }
        $lines.Add("search:           $($engine.engine): $($engine.annotated_moves) moves; $($parts -join '; ')")
        $hold = $engine.harness_overhead_ms
        if ($hold -and $hold.status -eq 'available') {
            $lines.Add((Format-HarnessInvariant "harness_hold_ms:  {0}: p50 {1}, p99 {2}, p999 {3}, max {4}; {5} of {6} moves over the margin" `
                @($engine.engine, $hold.p50, $hold.p99, $hold.p999, $hold.max, $hold.over_margin, $hold.moves_with_margin)))
        }
    }
    if ($results.tournament) {
        foreach ($pair in @($results.tournament.pairs)) {
            if (-not $pair) { continue }
            $ptnml = if ($pair.pentanomial) { "; ptnml [$($pair.pentanomial -join ', ')]" } else { "" }
            $lines.Add((Format-HarnessInvariant "pair:             {0} vs {1}: {2} W / {3} D / {4} L of {5}, Elo {6:0.0} [{7:0.0}, {8:0.0}]{9}" `
                @($pair.engine, $pair.opponent, $pair.wins, $pair.draws, $pair.losses, $pair.games,
                  $pair.elo, $pair.elo_lower, $pair.elo_upper, $ptnml)))
        }
        foreach ($row in @($results.tournament.standings)) {
            if (-not $row) { continue }
            $rating = if ($row.fixed) { Format-HarnessInvariant "{0:0.0} fixed" @($row.rating) }
                      else { Format-HarnessInvariant "{0:0.0} +/- {1:0.0}" @($row.rating, $row.error_95) }
            $lines.Add("standing:         $($row.rank). $($row.name) $rating, $($row.games) games")
        }
    }
    if ($results.analysis_unavailable) {
        $lines.Add("results_note:     $($results.analysis_unavailable)")
    }
    $lines
}

function Format-ColosseumHostLoad {
    # Colosseum CLI 0.6.0 reads, every 500 ms, how much of each slot's CPU time
    # went to work that is not the run's engines. It records and never refuses;
    # the manifest quotes the run's worst slot so a busy run is visible in it.
    param([Parameter(Mandatory)]$Record)
    $groups = @($Record.host_load.groups)
    if (-not $Record.host_load -or $groups.Count -eq 0) { return "host_load:        (not recorded)" }
    $mean = ($groups | Measure-Object -Property mean -Maximum).Maximum
    $p95 = ($groups | Measure-Object -Property p95 -Maximum).Maximum
    $max = ($groups | Measure-Object -Property max -Maximum).Maximum
    $unreadable = [int]$Record.host_load.unreadable_intervals
    "host_load:        share of a slot's CPU time outside the run's engines, worst slot: mean {0:N3}, 95th percentile {1:N3}, highest {2:N3}; {3} slot group(s){4}" -f
        $mean, $p95, $max, $groups.Count, $(if ($unreadable) { ", $unreadable unreadable interval(s)" } else { "" })
}

function Format-ColosseumNodeBudget {
    # Colosseum CLI 0.6.0 counts each side's moves that report more nodes than
    # its budget. Rarog's port stops on a poll every min(512, budget / 1024)
    # calls, so a move may run over by about one interval: a fixed-node read's
    # line for it is 1.01 times the budget (E.18.2's card, item 8). The line is
    # flagged here and judged by the read's registration.
    param([Parameter(Mandatory)]$Record, [double]$Line = 1.01)
    $lines = @()
    foreach ($engine in @($Record.results.telemetry.engines)) {
        $budget = $engine.node_budget
        if (-not $budget) { continue }
        $ratio = if ([double]$budget.budget -gt 0) { [double]$budget.max_nodes / [double]$budget.budget } else { 0 }
        $flag = if ($ratio -gt $Line) { " OVER the {0:N2} line" -f $Line } else { "" }
        $lines += ("node_budget:      {0} budget {1}, largest {2} ({3:N4} x), {4} of {5} moves over{6}" -f
            $engine.engine, $budget.budget, $budget.max_nodes, $ratio, $budget.over_budget, $budget.moves_with_budget, $flag)
    }
    if ($lines.Count -eq 0) { $lines = @("node_budget:      (not reported)") }
    $lines
}

function Format-ColosseumRailWarnings {
    # A tune whose first arms, `seed +/- c_0`, already leave a coordinate's
    # range plays that arm at the range end from iteration 1, a smaller
    # perturbation than the update assumes. The runner lists them in its dry
    # run (CLI 0.4.0); this records them. A warning, not a refusal: whether to
    # start there is the registration's decision.
    param([object[]]$Warnings)

    $items = @($Warnings | Where-Object { $_ })
    if ($items.Count -eq 0) { return "rail_warnings:    none" }
    $described = $items | ForEach-Object {
        $ends = @()
        if ($_.clamped_at_min) { $ends += "min $($_.min)" }
        if ($_.clamped_at_max) { $ends += "max $($_.max)" }
        Format-HarnessInvariant "{0} seed {1} c_0 {2:0.###} -> {3}" @($_.name, $_.seed, $_.c0, ($ends -join ' and '))
    }
    "rail_warnings:    $($described -join '; ')"
}

function Format-ColosseumClampWarnings {
    # A finished tune's arms clamped at a range end, per coordinate, from
    # result.json's tune_audit (SPSA result schema 4, CLI 0.4.0).
    param([object]$Result)

    # Before schema 4 the audit existed but never counted clamps.
    if (-not $Result -or -not $Result.tune_audit -or [int]$Result.schema_version -lt 4) {
        return "arm_clamps:       not recorded (result schema $(if ($Result) { $Result.schema_version } else { 'none' }))"
    }
    $clamped = @($Result.tune_audit.warnings | Where-Object { $_.kind -eq 'arms-clamped-at-range-end' } | ForEach-Object {
        "$($_.name) at min on $($_.clamped_at_min), at max on $($_.clamped_at_max) of $($_.completed_iterations) iterations"
    })
    "arm_clamps:       $(if ($clamped.Count -gt 0) { $clamped -join '; ' } else { 'none' })"
}
