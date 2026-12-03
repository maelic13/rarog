[CmdletBinding()]
param(
    [string[]]$Pgn = @(
        "tools/texel/data/selfplay-p1025a-zero-n8000-s1-g20000.pgn",
        "tools/texel/data/selfplay-p1025a-zero-n8000-s20001-g580000.pgn"
    ),
    [string]$DatasetDir = "tools/texel/data/hce-v2",
    [int]$TargetTrain = 2300000,
    [int]$Jobs = 14,
    [int]$NonlinearPositions = 200000,
    [int]$NonlinearEpochs = 40,
    [int]$LinearEpochs = 200,
    [int]$PolishEpochs = 60,
    [double]$LinearLearningRate = 0.3,
    [double]$LinearL2 = 0.0000001,
    # Every coefficient's status (free / fixed / excluded); the tuner reads
    # it at every stage. tools/texel/fit_manifest.py writes it.
    [string]$FitManifest = "tools/texel/hce_fit_manifest_v6.tsv",
    # Finish a run that stopped after its fit (local/tools/results/hce-fit-<stamp>):
    # its final vector is not refitted; verification and provenance run again
    # into a resume-<stamp> subdirectory, from the inputs the run recorded.
    [string]$Resume = "",
    # Leave the frozen test unread: the committed registration
    # (docs/experiments/<ID>.md) decides by games and reads the set afterwards
    # only if it needs the number, once, through the marker
    # frozen-test.<ID>.opened that summary.json names with the command.
    [string]$DeferFrozenTest = "",
    # The baseline's `bench 13` fingerprint, "N / EBF x.xxx", when the fit
    # starts from a branch rather than the head docs/PLAN.md declares.
    [string]$BaselineFingerprint = "",
    # Publish the dataset if it is missing, run the corpus contract checks a
    # fit runs first, and stop: no build, bench or fit.
    [switch]$ValidateDatasetOnly,
    # Start the first stage from this complete vector instead of the compiled
    # defaults (an initialization control); the baseline, K and the bake
    # still come from the defaults.
    [string]$InitialVector = "",
    [switch]$Smoke
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
$invariant = [Globalization.CultureInfo]::InvariantCulture

function Format-Double {
    param([double]$Value)
    return $Value.ToString("R", $invariant)
}

function Parse-Double {
    param([string]$Value)
    return [double]::Parse($Value, [Globalization.NumberStyles]::Float, $invariant)
}

$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot "../.."))
. (Join-Path $repo "tools\harness_common.ps1")
$python = Get-RarogPython
Set-Location -LiteralPath $repo
$gitRoot = (& git rev-parse --show-toplevel).Trim()
if ($LASTEXITCODE -ne 0 -or [IO.Path]::GetFullPath($gitRoot) -ne $repo) {
    throw "fit_complete.ps1 must run inside the Rarog repository"
}
$trackedStatus = (& git status --short --untracked-files=no)
if ($LASTEXITCODE -ne 0) { throw "git status failed" }
if ($trackedStatus -and -not $Smoke) {
    throw "tracked worktree changes present; commit or restore them before fitting"
}
if ($trackedStatus -and $Smoke) {
    Write-Warning "SMOKE mode is running against tracked tooling changes; production mode refuses this"
}

if ($ValidateDatasetOnly -and ($Smoke -or $Resume)) {
    throw "-ValidateDatasetOnly checks a real corpus; it excludes -Smoke and -Resume"
}
if ($InitialVector -and $Resume) {
    throw "-InitialVector applies to a new fit; a resumed run keeps its recorded start"
}

if ($DeferFrozenTest) {
    if ($Resume) { throw "-DeferFrozenTest applies to a new fit; a resumed run keeps its recorded choice" }
    if ($DeferFrozenTest -notmatch '^RAR-[A-Z][0-9]+$') {
        throw "-DeferFrozenTest takes an experiment ID such as RAR-E25, not '$DeferFrozenTest'"
    }
    $registration = "docs/experiments/$DeferFrozenTest.md"
    & git ls-files --error-unmatch -- $registration *> $null
    if ($LASTEXITCODE -ne 0 -and -not $Smoke) {
        throw "$registration is not a committed registration; a deferred reading is declared there first"
    }
}

$stamp = Get-Date -Format "yyyyMMdd_HHmmss"
if ($Resume) {
    if ($Smoke) { throw "-Resume and -Smoke are exclusive" }
    $runDir = [IO.Path]::GetFullPath($(if ([IO.Path]::IsPathRooted($Resume)) { $Resume } else { Join-Path $repo $Resume }))
    if (-not (Test-Path -LiteralPath (Join-Path $runDir "settings.json") -PathType Leaf)) {
        throw "$runDir is not a fit run directory"
    }
    # The stopped attempt's logs stay as they were; this pass writes beside them.
    $logDir = Join-Path $runDir "resume-$stamp"
} else {
    $runDir = Join-Path $repo "local/tools/results/hce-fit-$stamp"
    $logDir = $runDir
}
New-Item -ItemType Directory -Path $logDir | Out-Null

function Invoke-Logged {
    param(
        [Parameter(Mandatory)][string]$Name,
        [Parameter(Mandatory)][string]$File,
        [Parameter(Mandatory)][string[]]$Arguments
    )
    $log = Join-Path $logDir "$Name.log"
    Write-Host "`n== $Name =="
    & $File @Arguments *> $log
    $exitCode = $LASTEXITCODE
    Get-Content -LiteralPath $log | ForEach-Object { Write-Host $_ }
    if ($exitCode -ne 0) {
        throw "$Name failed with exit code $exitCode; see $log"
    }
    return $log
}

function Invoke-Bench {
    param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Engine)
    $inputPath = Join-Path $logDir "$Name.input.txt"
    $stdoutPath = Join-Path $logDir "$Name.stdout.log"
    $stderrPath = Join-Path $logDir "$Name.stderr.log"
    Set-Content -LiteralPath $inputPath -Value "bench 13" -Encoding ascii
    $process = Start-Process -FilePath $Engine -WindowStyle Hidden -Wait -PassThru `
        -RedirectStandardInput $inputPath -RedirectStandardOutput $stdoutPath `
        -RedirectStandardError $stderrPath
    if ($process.ExitCode -ne 0) {
        throw "$Name failed with exit code $($process.ExitCode)"
    }
    $text = (Get-Content -LiteralPath $stdoutPath -Raw) + (Get-Content -LiteralPath $stderrPath -Raw)
    Set-Content -LiteralPath (Join-Path $logDir "$Name.log") -Value $text -Encoding utf8
    Write-Host $text
    $nodesMatch = [regex]::Match($text, "Nodes searched\s*:\s*([0-9]+)")
    $ebfMatch = [regex]::Match($text, "Geomean EBF\s*:\s*([0-9.]+)")
    if (-not $nodesMatch.Success -or -not $ebfMatch.Success) {
        throw "$Name did not emit the benchmark fingerprint"
    }
    return [pscustomobject]@{
        Nodes = [int64]$nodesMatch.Groups[1].Value
        Ebf = Parse-Double $ebfMatch.Groups[1].Value
        Log = Join-Path $logDir "$Name.log"
    }
}

# The accepted head's `bench 13` fingerprint, read from docs/PLAN.md's
# `| Development head` row: the one place the documents declare it, which
# tools/diag/check_guide.py holds the rule files and PLAN to. A literal copied here went
# stale at every accepted change.
#
# WHAT THIS CANNOT PROVE. A fingerprint identifies the SEARCH, and a change
# confined to positions the bench suite never reaches is invisible to it. The
# KBN-K mate drive is exactly that: it moves KBN-K conversion from 19.4% to
# 96.9% and leaves `bench 13` byte-identical, because no bench tree reaches a
# bare-king minor-piece mate. So this guard will happily pass a tree carrying
# an unaccepted eval change. Check `git rev-parse HEAD` against the commit the
# fit is supposed to start from; the run manifest records it for that purpose.
function ConvertFrom-Fingerprint {
    param([Parameter(Mandatory)][string]$Text, [Parameter(Mandatory)][string]$Source)
    $m = [regex]::Match($Text, '(\d{1,3}(?:,\d{3})+) / EBF (\d\.\d{3})')
    if (-not $m.Success) { throw "$Source carries no 'N / EBF x.xxx' fingerprint" }
    [pscustomobject]@{
        Nodes  = [long]($m.Groups[1].Value -replace ',', '')
        Ebf    = [double]::Parse($m.Groups[2].Value, [Globalization.CultureInfo]::InvariantCulture)
        Source = $Source
    }
}

function Get-AcceptedFingerprint {
    $plan = Join-Path $repo "docs\PLAN.md"
    $row = Select-String -LiteralPath $plan -Pattern '^\| Development head' | Select-Object -First 1
    if (-not $row) { throw "docs/PLAN.md has no '| Development head' row to read the accepted fingerprint from" }
    ConvertFrom-Fingerprint $row.Line "docs/PLAN.md's Development head row"
}
$accepted = if ($BaselineFingerprint) {
    ConvertFrom-Fingerprint $BaselineFingerprint "-BaselineFingerprint"
} else {
    Get-AcceptedFingerprint
}
$script:AcceptedBenchNodes = $accepted.Nodes
$script:AcceptedBenchEbf = $accepted.Ebf

function Assert-BaselineFingerprint {
    param($Bench, [string]$Label)
    if ($Bench.Nodes -ne $script:AcceptedBenchNodes -or
        [Math]::Abs($Bench.Ebf - $script:AcceptedBenchEbf) -gt 0.0005) {
        throw ("$Label fingerprint is $($Bench.Nodes) / $($Bench.Ebf), expected " +
               "$script:AcceptedBenchNodes / $script:AcceptedBenchEbf")
    }
}

function Resolve-RepoPath {
    param([string]$Path)
    $full = [IO.Path]::GetFullPath((Join-Path $repo $Path))
    if (-not $full.StartsWith($repo + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
        throw "path escapes repository: $Path"
    }
    return $full
}

function Get-WdlCsvAudit {
    # With -AllowBlended a target may also be any number in [0, 1] (a blended
    # training target); it is counted apart, and a pure split never takes it.
    param([Parameter(Mandatory)][string]$Path, [switch]$AllowBlended)
    $counts = @{ "0" = 0L; "0.5" = 0L; "1" = 0L; "blended" = 0L }
    $rows = 0L
    $value = 0.0
    $reader = [IO.File]::OpenText($Path)
    try {
        while ($null -ne ($line = $reader.ReadLine())) {
            $sep = $line.LastIndexOf(';')
            if ($sep -lt 0) { throw "$Path row $($rows + 1) has no target separator" }
            $target = $line.Substring($sep + 1).Trim()
            if ($target -ne "blended" -and $counts.ContainsKey($target)) {
                $counts[$target]++
            } elseif ($AllowBlended -and
                      [double]::TryParse($target, [Globalization.NumberStyles]::Float,
                          [Globalization.CultureInfo]::InvariantCulture, [ref]$value) -and
                      $value -ge 0.0 -and $value -le 1.0) {
                $counts["blended"]++
            } else {
                throw "$Path row $($rows + 1) has non-WDL target '$target'"
            }
            $rows++
        }
    } finally {
        $reader.Dispose()
    }
    return [pscustomobject]@{ Rows = $rows; Counts = $counts }
}

function Get-EpdOpeningAudit {
    param([Parameter(Mandatory)][string]$Path)
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $rows = 0L
    foreach ($line in [IO.File]::ReadLines($Path)) {
        $parts = $line.Split(' ', [StringSplitOptions]::RemoveEmptyEntries)
        if ($parts.Count -lt 4) { throw "$Path opening $($rows + 1) is not a four-field FEN" }
        $fen4 = $parts[0..3] -join ' '
        if (-not $seen.Add($fen4)) { throw "$Path repeats opening '$fen4'" }
        $rows++
    }
    return $rows
}

# The files tools/texel/bake_params.py rewrites (the weight list and the
# material and piece-square constants); keep the two lists in step.
$sources = foreach ($rel in @("src/eval/params.rs", "src/eval/material.rs")) {
    $path = Join-Path $repo $rel
    $backup = Join-Path $logDir ((Split-Path -Leaf $rel) + ".baseline")
    Copy-Item -LiteralPath $path -Destination $backup
    [pscustomobject]@{
        Rel = $rel
        Path = $path
        Backup = $backup
        Hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash
    }
}
$sourceHashes = [ordered]@{}
foreach ($source in $sources) { $sourceHashes[$source.Rel] = $source.Hash }

# Names of the baked source files whose content differs from the baseline.
function Get-ChangedSources {
    @($sources | Where-Object {
        (Get-FileHash -Algorithm SHA256 -LiteralPath $_.Path).Hash -ne $_.Hash
    } | ForEach-Object { $_.Rel })
}

function Restore-Sources {
    foreach ($source in $sources) { Copy-Item -LiteralPath $source.Backup -Destination $source.Path -Force }
}

# Advance only the restored files' mtimes (their content hashes are the proof)
# so Cargo must rebuild; see the note at the restored-baseline build.
function Update-SourceTimes {
    foreach ($source in $sources) { [IO.File]::SetLastWriteTimeUtc($source.Path, [DateTime]::UtcNow) }
}
$sourceRestored = $false

try {
    $commit = (& git rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0) { throw "git rev-parse HEAD failed" }

    $frozenAlreadyRead = $false
    if ($Resume) {
        # A run that stopped after its fit: its vector is final, so only
        # verification and provenance run, from the inputs it recorded.
        $resumed = Get-Content -LiteralPath (Join-Path $runDir "settings.json") -Raw | ConvertFrom-Json
        if ([bool]$resumed.smoke) { throw "a smoke run is not resumed" }
        # A run that recorded its baseline fingerprint is checked against it,
        # whatever docs/PLAN.md declares now.
        if ($resumed.PSObject.Properties["baseline_fingerprint"]) {
            $recorded = $resumed.baseline_fingerprint
            if ($BaselineFingerprint -and
                ($accepted.Nodes -ne [long]$recorded.nodes -or $accepted.Ebf -ne [double]$recorded.ebf)) {
                throw "-BaselineFingerprint differs from the fingerprint this run recorded"
            }
            $script:AcceptedBenchNodes = [long]$recorded.nodes
            $script:AcceptedBenchEbf = [double]$recorded.ebf
        }
        foreach ($source in $sources) {
            if ($source.Hash -ne [string]$resumed.source_sha256.($source.Rel)) {
                throw "$($source.Rel) differs from the source this run fitted"
            }
        }
        $fitManifestPath = [string]$resumed.fit_manifest
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $fitManifestPath).Hash -ne
            [string]$resumed.fit_manifest_sha256) {
            throw "the fitting manifest changed since this run"
        }
        $train = [string]$resumed.train
        $validation = [string]$resumed.validation
        $test = [string]$resumed.frozen_test
        $dataset = Split-Path -Parent $train
        $datasetManifest = Join-Path $dataset "manifest.json"
        $manifest = Get-Content -LiteralPath $datasetManifest -Raw | ConvertFrom-Json
        foreach ($split in @("train", "validation", "test")) {
            $file = Join-Path $dataset "$split.csv"
            if ((Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash -ne $manifest.output_sha256.$split) {
                throw "$split.csv hash mismatch"
            }
        }
        $testMarker = if ($resumed.PSObject.Properties["frozen_test_marker"]) {
            [string]$resumed.frozen_test_marker
        } else {
            Join-Path $dataset "frozen-test.opened"
        }
        if ($resumed.PSObject.Properties["frozen_test_deferred_to"] -and $resumed.frozen_test_deferred_to) {
            $DeferFrozenTest = [string]$resumed.frozen_test_deferred_to
        }
        $baselineVector = Join-Path $runDir "00-source-defaults.txt"
        $final = Join-Path $runDir "04-final.txt"
        $finalFitLog = Join-Path $runDir "fit-04-final-polish.log"
        foreach ($file in @($baselineVector, $final, $finalFitLog)) {
            if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "missing $file" }
        }
        $polishText = Get-Content -LiteralPath $finalFitLog -Raw
        if ($polishText -notmatch "Best validation epoch") { throw "$finalFitLog records no completed polish" }
        # A run from before the frozen read moved behind the checks read it in
        # its polish; that reading stands and the set is not read again.
        $frozenAlreadyRead = $polishText -match "Frozen test loss = "
        if (-not $frozenAlreadyRead -and -not $DeferFrozenTest -and (Test-Path -LiteralPath $testMarker)) {
            throw "the frozen test is consumed but this run did not read it"
        }
        $kMatch = [regex]::Match(
            (Get-Content -LiteralPath (Join-Path $runDir "baseline-buckets.log") -Raw),
            "K = ([0-9]+(?:\.[0-9]+)?)"
        )
        if (-not $kMatch.Success) { throw "could not parse this run's K" }
        $fixedK = $kMatch.Groups[1].Value
        [ordered]@{
            schema = "rarog-complete-hce-fit-resume-v1"
            run_dir = $runDir
            fitted_commit = [string]$resumed.commit
            resume_commit = $commit
            final_vector_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $final).Hash
            frozen_test_read_in_polish = [bool]$frozenAlreadyRead
        } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $logDir "resume.json") -Encoding utf8

        [void](Invoke-Logged "build-tuner" "cargo" @("build", "--release", "--manifest-path", "tools/texel-tuner/Cargo.toml"))
        $tuner = Join-Path $repo "tools/texel-tuner/target/release/rarog-texel.exe"
        [void](Invoke-Logged "build-baseline" "cargo" @("build", "--release", "-p", "rarog", "--bin", "rarog"))
        $engine = Join-Path $repo "target/release/rarog.exe"
        $baselineBench = Invoke-Bench "bench-baseline" $engine
        Assert-BaselineFingerprint $baselineBench "resumed baseline"
        Copy-Item -LiteralPath $engine -Destination (Join-Path $logDir "rarog-baseline.exe")
    } else {
        if ($Smoke) {
            $train = Resolve-RepoPath "tools/texel/data/train.csv"
            $validation = Resolve-RepoPath "tools/texel/data/holdout.csv"
            $test = $validation
            $NonlinearPositions = 20
            $NonlinearEpochs = 1
            $LinearEpochs = 1
            $PolishEpochs = 1
            $linearMax = 1000
            $datasetManifest = $null
            $testMarker = if ($DeferFrozenTest) { Join-Path $logDir "smoke-test.$DeferFrozenTest.opened" } else { $null }
            Write-Host "SMOKE mode: legacy data, tiny bounded fits, no dataset publication"
        } else {
            $dataset = Resolve-RepoPath $DatasetDir
            $manifestPath = Join-Path $dataset "manifest.json"
            if (-not (Test-Path -LiteralPath $manifestPath)) {
                if (Test-Path -LiteralPath $dataset) {
                    throw "$dataset exists without manifest.json; refusing ambiguous publication target"
                }
                $pgnPaths = @($Pgn | ForEach-Object {
                    $resolved = Resolve-RepoPath $_
                    if (-not (Test-Path -LiteralPath $resolved -PathType Leaf)) { throw "missing PGN $resolved" }
                    $resolved
                })
                $extractArgs = @(
                    "tools/texel/extract_parallel.py"
                ) + $pgnPaths + @(
                    "--out-dir", $dataset,
                    "--target-train", [string]$TargetTrain,
                    "--jobs", [string]$Jobs
                )
                [void](Invoke-Logged "dataset-audit" $python ($extractArgs + "--audit-only"))
                [void](Invoke-Logged "dataset-publish" $python $extractArgs)
            }
            # Validate both reused and freshly published corpora through the same
            # path. Publication success is not a substitute for checking what was
            # actually written.
            $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
            $expectedHeldout = [Math]::Round($TargetTrain / 18.0)
            # A NAMED WHITELIST, not a relaxation. The point of this check is that a
            # corpus whose labels mean something different must not be fitted as if
            # they meant self-play WDL -- and it correctly refused RAR-E08's arm B,
            # whose <=6-man positions carry Syzygy verdicts instead of game results.
            # The fix is to name the second contract, not to widen the test: an
            # unrecognised label string still throws, and each accepted contract is
            # written down here with what it means.
            $acceptedLabels = @(
                # hce-v2 and any corpus generated the same way.
                "white-perspective self-play WDL",
                # RAR-E08 arm B: identical rows, with every position of 6 men or
                # fewer relabelled to its tablebase verdict, cursed wins counted as
                # draws. See tools/texel/relabel_tb.py.
                "white-perspective self-play WDL, <=6-man Syzygy corrected"
            )
            # Blended training targets, a NAMED list for the same reason: pure
            # outcomes, or C.13.6's blend (RAR-E67), half outcome and half the
            # datagen search's score through the tuner's own sigmoid at the K
            # RAR-E61's fit pinned. Validation and test stay pure in every case.
            $blendK = if ($null -eq $manifest.train_blend_k) { $null } else { [double]$manifest.train_blend_k }
            $pureTarget = [double]$manifest.train_blend -eq 1.0
            $c136Blend = [double]$manifest.train_blend -eq 0.5 -and $null -ne $blendK -and
                [math]::Abs($blendK - 1.6166) -lt 1e-9
            if ($manifest.schema -ne "rarog-hce-wdl-v2" -or
                $acceptedLabels -notcontains $manifest.label -or
                -not ($pureTarget -or $c136Blend)) {
                throw ("dataset label contract '$($manifest.label)' is not one this " +
                       "runner knows how to fit; accepted: $($acceptedLabels -join ' | ')")
            }
            if ([int]$manifest.rows.train -ne $TargetTrain) {
                throw "dataset train rows are $($manifest.rows.train), expected $TargetTrain"
            }
            if ([int]$manifest.rows.validation -ne $expectedHeldout -or
                [int]$manifest.rows.test -ne $expectedHeldout) {
                throw "dataset validation/test sizes do not match the frozen 5%/5% contract"
            }
            if ([int]$manifest.parse_errors -ne 0 -or
                [int]$manifest.paired_replays_discarded -ne 0) {
                throw "dataset records parse errors or replayed starts"
            }
            # A NAMED LIST of corpus contracts, exactly as $acceptedLabels above is
            # a named list of label contracts, and for the same reason: the check
            # exists so a corpus generated a different way is not fitted as if it
            # were the one the accepted head came from. Adding a corpus means
            # NAMING it here with the profile and start count it was actually built
            # at -- never widening the comparison or deleting it. An unlisted
            # profile, or a listed one at the wrong start count, still throws.
            #
            # The start count is pinned per contract because it is the evidence
            # that every opening was used exactly once: the extractor counts it,
            # the datagen provenance below must sum to it, and the book audit
            # proves the ranges never wrapped. A count that drifts means a segment
            # was rerun or a book was reused.
            $acceptedCorpora = @(
                # hce-v2: 750,000-opening phase-BALANCED beast_seed.epd, adjudicated
                # self-play. The corpus RAR-E06 and RAR-E08 were fitted on.
                [pscustomobject]@{ Adjudication = "datagen-v1"; Starts = 600000 },
                # hce-v3: 1,000,000-opening phase-WEIGHTED phase_book_v1.epd
                # at 50/10/10/10/20, NO adjudication. The balanced book could not
                # reach the row target at any schedule; see
                # analysis/texel_corpus_book_shape_2026-09-02.md.
                [pscustomobject]@{ Adjudication = "datagen-v2"; Starts = 602619 },
                # hce-v4: the same book and profile from start 1, labelled by the
                # Phase C frozen head; the count is the 3,000-game pilot's
                # preflight (PLAN C.2).
                [pscustomobject]@{ Adjudication = "datagen-v2"; Starts = 612747 },
                # hce-v5: C.8's first cycle, the same book and profile from
                # start 1, labelled by the accepted head (52cc6de); the count
                # is its 3,000-game pilot's preflight (PLAN C.8.1).
                [pscustomobject]@{ Adjudication = "datagen-v2"; Starts = 595240 },
                # hce-v6: C.8's second cycle, the same book and profile from
                # start 1, labelled by the cycle-1 head (bfd008a) on Colosseum;
                # the count is its pilot's preflight (PLAN C.8.5).
                [pscustomobject]@{ Adjudication = "datagen-v2"; Starts = 569664 }
            )
            $corpusProfile = [string]$manifest.label_contract.adjudication.Name
            $corpusStarts = [int]$manifest.independent_starts
            $corpusMatch = @($acceptedCorpora | Where-Object {
                $_.Adjudication -eq $corpusProfile -and $_.Starts -eq $corpusStarts
            })
            if ($corpusMatch.Count -ne 1) {
                $known = ($acceptedCorpora | ForEach-Object {
                    "$($_.Adjudication)/$($_.Starts)"
                }) -join ' | '
                throw ("corpus contract '$corpusProfile' at $corpusStarts independent " +
                       "starts is not one this runner knows how to fit; accepted: $known")
            }
            if ([int]$manifest.recorded_games -ne $corpusStarts) {
                throw ("recorded games $([int]$manifest.recorded_games) do not equal " +
                       "$corpusStarts independent starts; a start was replayed")
            }
            $bookOpenings = $null
            $bookAudited = $false
            $usedOpenings = 0
            foreach ($input in $manifest.inputs) {
                $provenancePath = [string]$input.provenance_manifest
                if (-not (Test-Path -LiteralPath $provenancePath -PathType Leaf)) {
                    throw "missing datagen provenance $provenancePath"
                }
                $actualProvenanceHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $provenancePath).Hash
                if ($actualProvenanceHash -ne [string]$input.provenance_manifest_sha256) {
                    throw "datagen provenance hash mismatch for $provenancePath"
                }
                $provenance = Get-Content -LiteralPath $provenancePath -Raw | ConvertFrom-Json
                if ($null -eq $bookOpenings) { $bookOpenings = [int]$provenance.book.openings }
                if ([int]$provenance.book.openings -ne $bookOpenings -or
                    [string]$provenance.book.sha256 -ne [string]$manifest.label_contract.book_sha256 -or
                    [int]$provenance.book.seed -ne [int]$manifest.label_contract.book_seed) {
                    throw "datagen inputs do not share one opening-book contract"
                }
                if (-not $bookAudited) {
                    if ([string]$provenance.book.format -ne "epd") {
                        throw "qualified HCE datagen requires an auditable EPD opening book"
                    }
                    $bookPath = [string]$provenance.book.path
                    if (-not (Test-Path -LiteralPath $bookPath -PathType Leaf)) {
                        throw "missing opening book $bookPath"
                    }
                    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $bookPath).Hash -ne
                        [string]$provenance.book.sha256) {
                        throw "opening-book hash mismatch for $bookPath"
                    }
                    $uniqueBookRows = Get-EpdOpeningAudit $bookPath
                    if ($uniqueBookRows -ne $bookOpenings) {
                        throw "opening book contains $uniqueBookRows unique starts, manifest records $bookOpenings"
                    }
                    $bookAudited = $true
                }
                if ([int]$provenance.book.end -gt $bookOpenings) {
                    throw "datagen range wraps the $bookOpenings-opening book"
                }
                $usedOpenings += [int]$provenance.games
            }
            if ($bookOpenings -lt [int]$manifest.independent_starts -or
                $usedOpenings -ne [int]$manifest.independent_starts) {
                throw "opening book is too small or its recorded ranges do not cover every independent start once"
            }
            foreach ($split in @("train", "validation", "test")) {
                $file = Join-Path $dataset "$split.csv"
                if (-not (Test-Path -LiteralPath $file)) { throw "missing frozen dataset file $file" }
                $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash
                $expected = $manifest.output_sha256.$split
                if ($actual -ne $expected) { throw "$split.csv hash mismatch" }
                $wdl = Get-WdlCsvAudit $file -AllowBlended:($split -eq "train" -and $c136Blend)
                if ($wdl.Rows -ne [int]$manifest.rows.$split) {
                    throw "$split.csv contains $($wdl.Rows) rows, expected $($manifest.rows.$split)"
                }
                Write-Host ("  {0}: {1:N0} rows (0={2:N0}, 0.5={3:N0}, 1={4:N0}, blended={5:N0})" -f `
                    $split, $wdl.Rows, $wdl.Counts["0"], $wdl.Counts["0.5"], $wdl.Counts["1"],
                    $wdl.Counts["blended"])
            }
            Write-Host "Hash/row/WDL-verified frozen dataset $dataset"
            Write-Host "Opening provenance: $usedOpenings independent starts from a $bookOpenings-opening book"
            $train = Join-Path $dataset "train.csv"
            $validation = Join-Path $dataset "validation.csv"
            $test = Join-Path $dataset "test.csv"
            $datasetManifest = Join-Path $dataset "manifest.json"
            if ($DeferFrozenTest) {
                $testMarker = Join-Path $dataset "frozen-test.$DeferFrozenTest.opened"
                if (Test-Path -LiteralPath $testMarker) {
                    throw "$DeferFrozenTest has already read the frozen test; see $testMarker"
                }
            } else {
                $testMarker = Join-Path $dataset "frozen-test.opened"
                if (Test-Path -LiteralPath $testMarker) {
                    throw ("frozen test was already consumed; see $testMarker " +
                           "(a registration that reads it after its games takes -DeferFrozenTest <experiment ID>)")
                }
            }
            if ($ValidateDatasetOnly) {
                # Nothing was patched, so the cleanup has nothing to restore or rebuild.
                $sourceRestored = $true
                Write-Host ("CORPUS CONTRACT PASSED: $dataset " +
                            "(test marker absent: $(-not (Test-Path -LiteralPath $testMarker)))")
                exit 0
            }
            $linearMax = 0
        }

        $fitManifestPath = Resolve-RepoPath $FitManifest
        if (-not (Test-Path -LiteralPath $fitManifestPath -PathType Leaf)) {
            throw "missing fitting manifest $fitManifestPath"
        }
        $initialCopy = $null
        if ($InitialVector) {
            $initialSource = Resolve-RepoPath $InitialVector
            if (-not (Test-Path -LiteralPath $initialSource -PathType Leaf)) {
                throw "missing initial vector $initialSource"
            }
            $initialCopy = Join-Path $runDir "00-initial.txt"
            Copy-Item -LiteralPath $initialSource -Destination $initialCopy
        }
        $settings = [ordered]@{
            schema = "rarog-complete-hce-fit-v6"
            commit = $commit
            baseline_fingerprint = [ordered]@{
                nodes = $script:AcceptedBenchNodes
                ebf = $script:AcceptedBenchEbf
                source = $accepted.Source
            }
            frozen_test_marker = $testMarker
            frozen_test_deferred_to = if ($DeferFrozenTest) { $DeferFrozenTest } else { $null }
            source_sha256 = $sourceHashes
            smoke = [bool]$Smoke
            target_train = $TargetTrain
            nonlinear_positions = $NonlinearPositions
            nonlinear_epochs = $NonlinearEpochs
            linear_epochs = $LinearEpochs
            polish_epochs = $PolishEpochs
            linear_learning_rate = $LinearLearningRate
            linear_l2 = $LinearL2
            train = $train
            validation = $validation
            frozen_test = $test
            frozen_test_baseline = (Join-Path $runDir "00-source-defaults.txt")
            label_contract = if ($Smoke) { "legacy smoke data" } else { [string]$manifest.label }
            fit_manifest = $fitManifestPath
            fit_manifest_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $fitManifestPath).Hash
            initial_vector = if ($initialCopy) { $InitialVector } else { "source defaults" }
            initial_vector_sha256 = if ($initialCopy) { (Get-FileHash -Algorithm SHA256 -LiteralPath $initialCopy).Hash } else { $null }
            schedule = @("nonlinear", "complete-linear", "nonlinear", "complete-linear-polish", "frozen-test-after-checks")
        }
        $settings | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $runDir "settings.json") -Encoding utf8

        [void](Invoke-Logged "build-tuner" "cargo" @("build", "--release", "--manifest-path", "tools/texel-tuner/Cargo.toml"))
        $tuner = Join-Path $repo "tools/texel-tuner/target/release/rarog-texel.exe"
        $baselineVector = Join-Path $runDir "00-source-defaults.txt"
        [void](Invoke-Logged "write-source-defaults" $tuner @("--write-defaults", $baselineVector))
        [void](Invoke-Logged "instrument-coverage" $tuner @("--audit-coverage", $fitManifestPath))
        [void](Invoke-Logged "trace-verify-baseline" $tuner @("--verify", $validation))
        $supportArgs = @("--feature-support", $train)
        if ($linearMax -gt 0) { $supportArgs += @("--max-positions", [string]$linearMax) }
        [void](Invoke-Logged "feature-support" $tuner $supportArgs)
        $bucketLog = Invoke-Logged "baseline-buckets" $tuner @("--buckets", $validation)
        $bucketText = Get-Content -LiteralPath $bucketLog -Raw
        $kMatch = [regex]::Match($bucketText, "K = ([0-9]+(?:\.[0-9]+)?)")
        if (-not $kMatch.Success) { throw "could not parse fitted K" }
        $fixedK = $kMatch.Groups[1].Value
        Write-Host "Pinned K for every stage: $fixedK"

        [void](Invoke-Logged "build-baseline" "cargo" @("build", "--release", "-p", "rarog", "--bin", "rarog"))
        $engine = Join-Path $repo "target/release/rarog.exe"
        $baselineBench = Invoke-Bench "bench-baseline" $engine
        Assert-BaselineFingerprint $baselineBench "initial baseline"
        Copy-Item -LiteralPath $engine -Destination (Join-Path $runDir "rarog-baseline.exe")

        $ks1 = Join-Path $runDir "01-kingsafety.txt"
        $linear1 = Join-Path $runDir "02-complete-linear.txt"
        $ks2 = Join-Path $runDir "03-kingsafety.txt"
        $final = Join-Path $runDir "04-final.txt"

        $firstArgs = @(
            "--tune-kingsafety", $train, $validation, $ks1,
            "--manifest", $fitManifestPath,
            "--epochs", [string]$NonlinearEpochs,
            "--max-positions", [string]$NonlinearPositions,
            "--fix-k", $fixedK
        )
        if ($initialCopy) { $firstArgs += @("--initial", $initialCopy) }
        [void](Invoke-Logged "fit-01-kingsafety" $tuner $firstArgs)

        $linearArgs = @(
            "--tune", "complete", $train, $validation, $linear1,
            "--manifest", $fitManifestPath,
            "--initial", $ks1,
            "--epochs", [string]$LinearEpochs,
            "--lr", (Format-Double $LinearLearningRate),
            "--l2", (Format-Double $LinearL2),
            "--fix-k", $fixedK
        )
        if ($linearMax -gt 0) { $linearArgs += @("--max-positions", [string]$linearMax) }
        [void](Invoke-Logged "fit-02-complete-linear" $tuner $linearArgs)

        [void](Invoke-Logged "fit-03-kingsafety" $tuner @(
            "--tune-kingsafety", $train, $validation, $ks2,
            "--manifest", $fitManifestPath,
            "--initial", $linear1,
            "--epochs", [string]$NonlinearEpochs,
            "--max-positions", [string]$NonlinearPositions,
            "--fix-k", $fixedK
        ))

        $polishArgs = @(
            "--tune", "complete", $train, $validation, $final,
            "--manifest", $fitManifestPath,
            "--initial", $ks2,
            "--epochs", [string]$PolishEpochs,
            "--lr", (Format-Double $LinearLearningRate),
            "--l2", (Format-Double $LinearL2),
            "--fix-k", $fixedK
        )
        if ($linearMax -gt 0) { $polishArgs += @("--max-positions", [string]$linearMax) }
        $finalFitLog = Invoke-Logged "fit-04-final-polish" $tuner $polishArgs
    }
    [void](Invoke-Logged "trace-verify-final-vector" $tuner @("--verify", $validation, "--weights", $final))

    [void](Invoke-Logged "bake-final-vector" $python @("tools/texel/bake_params.py", $final))
    if (@(Get-ChangedSources).Count -eq 0) { throw "final vector baked no source movement" }
    [void](Invoke-Logged "format-candidate" "cargo" @("fmt"))
    [void](Invoke-Logged "format-check-candidate" "cargo" @("fmt", "--check"))
    if (-not $Smoke) {
        [void](Invoke-Logged "test-candidate-debug" "cargo" @("test", "--workspace", "--all-targets"))
        [void](Invoke-Logged "test-candidate-release" "cargo" @("test", "--workspace", "--all-targets", "--release"))
        [void](Invoke-Logged "clippy-candidate" "cargo" @("clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"))
    }
    [void](Invoke-Logged "build-candidate" "cargo" @("build", "--release", "-p", "rarog", "--bin", "rarog"))
    $candidateBench = Invoke-Bench "bench-candidate" $engine
    Copy-Item -LiteralPath $engine -Destination (Join-Path $logDir "rarog-candidate.exe")
    # The frozen test is read once, only now: a candidate that fails a suite or
    # its bench stops the run with the set unread.
    if ($DeferFrozenTest) {
        $frozenLog = $null
    } elseif ($frozenAlreadyRead) {
        $frozenLog = $finalFitLog
    } else {
        $frozenMarker = if ($testMarker) { $testMarker } else { Join-Path $logDir "smoke-test.opened" }
        $frozenLog = Invoke-Logged "fit-05-frozen-test" $tuner @(
            "--compare-frozen", $test, $baselineVector, $final, $frozenMarker, "--fix-k", $fixedK
        )
    }
    $candidatePatch = Join-Path $logDir "candidate-eval.patch"
    $candidatePatchStderr = Join-Path $logDir "candidate-eval.patch.stderr.log"
    & git diff "--output=$candidatePatch" -- @($sources | ForEach-Object { $_.Rel }) 2> $candidatePatchStderr
    if ($LASTEXITCODE -ne 0) { throw "git diff failed" }
    if (-not (Test-Path -LiteralPath $candidatePatch) -or
        (Get-Item -LiteralPath $candidatePatch).Length -eq 0) {
        throw "candidate patch is empty"
    }

    Restore-Sources
    [void](Invoke-Logged "format-restored" "cargo" @("fmt"))
    $unrestored = @(Get-ChangedSources)
    if ($unrestored.Count -ne 0) { throw "$($unrestored -join ', ') did not restore byte-for-byte" }
    [void](Invoke-Logged "check-candidate-patch" "git" @("apply", "--check", $candidatePatch))
    # The restored file can have an older timestamp than the freshly built
    # candidate. A plain cargo build then legally reuses the candidate binary.
    # Advance only its mtime (the content hash above remains the proof) so Cargo
    # must rebuild it. `cargo clean -p rarog` does not reliably remove the final
    # executable/fingerprint on this workspace layout.
    Update-SourceTimes
    [void](Invoke-Logged "build-restored-baseline" "cargo" @("build", "--release", "-p", "rarog", "--bin", "rarog"))
    $restoredBench = Invoke-Bench "bench-restored-baseline" $engine
    Assert-BaselineFingerprint $restoredBench "restored baseline"
    $sourceRestored = $true

    $finalFitText = Get-Content -LiteralPath $finalFitLog -Raw
    $validationMatch = [regex]::Match(
        $finalFitText,
        "Best validation epoch ([0-9]+) \(validation=([0-9.]+)\)"
    )
    $persistedValidationMatch = [regex]::Match(
        $finalFitText,
        "Persisted rounded validation loss = ([0-9.]+)"
    )
    if (-not $validationMatch.Success -or -not $persistedValidationMatch.Success) {
        throw "could not parse the validation result from $finalFitLog"
    }
    if ($DeferFrozenTest) {
        # The vectors and K the later reading uses, kept in the run directory.
        $frozenResult = [ordered]@{
            deferred_to = $DeferFrozenTest
            marker = $testMarker
            command = ("tools/texel-tuner/target/release/rarog-texel.exe --compare-frozen " +
                       "`"$test`" `"$baselineVector`" `"$final`" `"$testMarker`" --fix-k $fixedK")
        }
        $frozenLine = "deferred to $DeferFrozenTest (summary.json names the command)"
    } else {
        $testMatch = [regex]::Match(
            (Get-Content -LiteralPath $frozenLog -Raw),
            "Frozen test loss = ([0-9.]+) \(source baseline ([0-9.]+), delta ([+-][0-9.]+)\)"
        )
        if (-not $testMatch.Success) { throw "could not parse the frozen result from $frozenLog" }
        $frozenResult = [ordered]@{
            loss = Parse-Double $testMatch.Groups[1].Value
            source_baseline_loss = Parse-Double $testMatch.Groups[2].Value
            delta = Parse-Double $testMatch.Groups[3].Value
        }
        $frozenLine = "$($testMatch.Groups[1].Value) (delta $($testMatch.Groups[3].Value))"
    }

    $summary = [ordered]@{
        schema = "rarog-complete-hce-fit-result-v3"
        status = "complete"
        run_dir = $runDir
        resume_dir = if ($Resume) { $logDir } else { $null }
        frozen_test_log = $frozenLog
        final_vector = $final
        fixed_k = Parse-Double $fixedK
        baseline = @{ nodes = $baselineBench.Nodes; ebf = $baselineBench.Ebf }
        candidate = @{ nodes = $candidateBench.Nodes; ebf = $candidateBench.Ebf }
        restored_baseline = @{ nodes = $restoredBench.Nodes; ebf = $restoredBench.Ebf }
        final_validation = @{
            best_epoch = [int]$validationMatch.Groups[1].Value
            selection_loss = Parse-Double $validationMatch.Groups[2].Value
            persisted_rounded_loss = Parse-Double $persistedValidationMatch.Groups[1].Value
        }
        frozen_test = $frozenResult
        dataset_manifest_sha256 = if ($datasetManifest) {
            (Get-FileHash -Algorithm SHA256 -LiteralPath $datasetManifest).Hash
        } else { $null }
        frozen_test_marker = if ($testMarker) { $testMarker } else { $null }
        frozen_test_marker_sha256 = if ($testMarker -and -not $DeferFrozenTest) {
            (Get-FileHash -Algorithm SHA256 -LiteralPath $testMarker).Hash
        } else { $null }
        final_vector_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $final).Hash
        source_vector_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $baselineVector).Hash
        candidate_patch_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $candidatePatch).Hash
        candidate_exe_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $logDir "rarog-candidate.exe")).Hash
        source_restored = $true
        frozen_test_opened_once = [bool]$testMarker -and -not $DeferFrozenTest
        frozen_test_deferred_to = if ($DeferFrozenTest) { $DeferFrozenTest } else { $null }
        frozen_test_read_after_checks = -not $frozenAlreadyRead -and -not $DeferFrozenTest
        strength_verdict = "not run; register SPRT only after reviewing this offline fit"
    }
    $summary | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $runDir "summary.json") -Encoding utf8
    Write-Host "`nCOMPLETE: $runDir"
    Write-Host "Final vector: $final"
    Write-Host "Frozen test: $frozenLine"
    Write-Host "Candidate bench: $($candidateBench.Nodes) / $($candidateBench.Ebf)"
    Write-Host "Source restored and release binary rebuilt to $script:AcceptedBenchNodes / $script:AcceptedBenchEbf."
} finally {
    if (-not $sourceRestored) {
        Restore-Sources
        $unrestored = @(Get-ChangedSources)
        if ($unrestored.Count -ne 0) {
            Write-Error "EMERGENCY RESTORE FAILED for $($unrestored -join ', ')"
        } else {
            Write-Warning "Restored $($sources.Rel -join ', ') after interrupted/failed run; rebuilding the normal release binary"
            Update-SourceTimes
            & cargo build --release -p rarog --bin rarog
            $rebuildExit = $LASTEXITCODE
            if ($rebuildExit -ne 0) {
                Write-Error "Emergency normal release rebuild failed with exit code $rebuildExit; do not measure target/release/rarog.exe"
            } else {
                Write-Host "Normal release binary rebuilt after emergency restore."
            }
        }
    }
}
