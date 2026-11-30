<#
Get-RarogPython (tools/harness_common.ps1): an activated environment of any
name wins, else the repository's .venv, and with neither it refuses rather
than fall back to the system Python.

    pwsh -NoProfile -File tools/diag/test_python_resolver.ps1
#>
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$failures = 0
function Check([string]$Name, [scriptblock]$Body) {
    try { & $Body; Write-Host "ok    $Name" }
    catch { Write-Host "FAIL  ${Name}: $_"; $script:failures++ }
}

$scratch = Join-Path ([IO.Path]::GetTempPath()) ("rarog-resolver-" + [guid]::NewGuid())
$saved = @{ VIRTUAL_ENV = $env:VIRTUAL_ENV; CONDA_PREFIX = $env:CONDA_PREFIX }
try {
    . (Join-Path $repo "tools\harness_common.ps1")

    # An activated environment, whatever its name, comes first.
    $named = Join-Path $scratch "some-env-name"
    New-Item -ItemType Directory -Force -Path (Join-Path $named "Scripts") | Out-Null
    Set-Content -LiteralPath (Join-Path $named "Scripts\python.exe") -Value ""
    Check "an activated venv of any name" {
        $env:VIRTUAL_ENV = $named; $env:CONDA_PREFIX = $null
        if ((Get-RarogPython) -ne (Join-Path $named "Scripts\python.exe")) { throw "got $(Get-RarogPython)" }
    }
    # A conda prefix keeps python.exe at its root.
    $conda = Join-Path $scratch "conda-env"
    New-Item -ItemType Directory -Force -Path $conda | Out-Null
    Set-Content -LiteralPath (Join-Path $conda "python.exe") -Value ""
    Check "an activated conda environment" {
        $env:VIRTUAL_ENV = $null; $env:CONDA_PREFIX = $conda
        if ((Get-RarogPython) -ne (Join-Path $conda "python.exe")) { throw "got $(Get-RarogPython)" }
    }
    # Nothing activated: the repository's .venv, when it exists.
    $env:VIRTUAL_ENV = $null; $env:CONDA_PREFIX = $null
    $repoPython = Join-Path $repo ".venv\Scripts\python.exe"
    if (Test-Path -LiteralPath $repoPython) {
        Check "the repository's .venv" {
            if ((Get-RarogPython) -ne $repoPython) { throw "got $(Get-RarogPython)" }
        }
    } else {
        Write-Host "skip  the repository's .venv (none here)"
    }
    # Nothing activated and no .venv: a copy of the helper in a tree without
    # one refuses, naming how to make it.
    $bare = Join-Path $scratch "bare\tools"
    New-Item -ItemType Directory -Force -Path $bare | Out-Null
    Copy-Item (Join-Path $repo "tools\harness_common.ps1") $bare
    Check "no environment is refused, not replaced by the system Python" {
        $message = pwsh -NoProfile -Command ". '$bare\harness_common.ps1'; try { Get-RarogPython; 'NO REFUSAL' } catch { `$_.Exception.Message }"
        if ("$message" -notmatch "No Python environment" -or "$message" -notmatch "pip install --group tools") {
            throw "got: $message"
        }
    }
} finally {
    $env:VIRTUAL_ENV = $saved.VIRTUAL_ENV
    $env:CONDA_PREFIX = $saved.CONDA_PREFIX
    Remove-Item -Recurse -Force -LiteralPath $scratch -ErrorAction SilentlyContinue
}
if ($failures) { Write-Host "$failures case(s) failed"; exit 1 }
Write-Host "every case behaved"
