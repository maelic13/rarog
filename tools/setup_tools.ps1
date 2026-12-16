<#
.SYNOPSIS
    Stage Colosseum CLI and the UHO book.

.DESCRIPTION
    Makes the Rarog measurement toolchain self-contained inside the repo. Run it
    once after cloning, and again whenever the pin changes.

    After this script:
      - tools/bin/colosseum-cli.exe, the harness, at the exact SHA-256
        tools/colosseum/colosseum.pin.json names
      - tools/books/UHO_Lichess_4852_v1.epd (when present in -BookSource)

    fastchess and weather-factory, the backup runners, were retired on
    2026-12-16 (PLAN E.18.3, maintainer direction): Colosseum CLI 0.6.0 does
    every job they did. This script no longer stages them.

    Opening books are git-ignored. The UHO strength-test book is copied from
    -BookSource when it is not already staged.

.PARAMETER BookSource
    Directory containing UHO_Lichess_4852_v1.epd. Default D:\chess\books.

.PARAMETER ColosseumSource
    Where a local Colosseum build lives, when the pin names one. Defaults to the
    repository the pin file records.

.EXAMPLE
    ./tools/setup_tools.ps1
#>
param(
    [string]$BookSource = "D:\chess\books",
    [string]$ColosseumSource = ""
)

$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "harness_common.ps1")

$binDir   = Join-Path $PSScriptRoot "bin"
$booksDir = Join-Path $PSScriptRoot "books"
New-Item -ItemType Directory -Force -Path $binDir | Out-Null
New-Item -ItemType Directory -Force -Path $booksDir | Out-Null

# ── Colosseum CLI, the harness ───────────────────────────────────────
# Pinned by BOTH its source revision and its SHA-256, and only the hash can be
# enforced: a stripped release executable does not carry the revision it was
# built from. A runner that is not the pinned one is a silent instrument change,
# so a mismatch refuses rather than replaces. Re-pinning to another published
# release is an edit to colosseum.pin.json alone.
$colosseumPinPath = Join-Path $PSScriptRoot "colosseum\colosseum.pin.json"
$colosseumPin = Get-ColosseumPin -PinPath $colosseumPinPath
$colosseumExe = Join-Path $binDir "colosseum-cli.exe"
$stageColosseum = $true
if (Test-Path -LiteralPath $colosseumExe) {
    $stagedHash = Get-HarnessSha256 $colosseumExe
    if ($stagedHash -eq $colosseumPin.sha256) {
        $stageColosseum = $false
    } else {
        Write-Warning ("tools/bin/colosseum-cli.exe is $stagedHash, not the pinned " +
            "$($colosseumPin.sha256); re-staging from the pin.")
    }
}

if ($stageColosseum) {
    if ($colosseumPin.archive) {
        # The published archive. Its own SHA-256 is the digest GitHub publishes
        # for the asset (the release has no SHA256SUMS file), and the executable
        # inside it must still match the pin: two hashes, checked separately,
        # because a correct archive can still hold the wrong binary.
        $archiveUrl = $colosseumPin.archive.url
        if (-not $archiveUrl) { throw "$colosseumPinPath declares an archive with no url." }
        Write-Host "Downloading Colosseum CLI $($colosseumPin.archive.tag)..."
        # Expand-Archive validates the extension, so the temporary file keeps it.
        if ($archiveUrl -notmatch '\.zip$') {
            throw ("$colosseumPinPath names '$archiveUrl', which is not a .zip; this staging path " +
                   "reads the Windows release asset. Stage another platform's archive by hand.")
        }
        $archivePath = Join-Path $binDir "colosseum-cli-archive.zip"
        Invoke-WebRequest -Uri $archiveUrl -OutFile $archivePath
        try {
            if ($colosseumPin.archive.sha256) {
                $actual = Get-HarnessSha256 $archivePath
                if ($actual -ne $colosseumPin.archive.sha256) {
                    throw ("Colosseum archive SHA-256 mismatch: expected " +
                           "$($colosseumPin.archive.sha256), got $actual")
                }
                Write-Host "  Archive SHA-256 verified against the pin."
            }
            $extractDir = Join-Path ([System.IO.Path]::GetTempPath()) ("rarog-colosseum-" + [guid]::NewGuid())
            New-Item -ItemType Directory -Path $extractDir | Out-Null
            try {
                Expand-Archive -Path $archivePath -DestinationPath $extractDir -Force
                $found = @(Get-ChildItem -LiteralPath $extractDir -Recurse -Filter "colosseum-cli.exe" -File)
                if ($found.Count -ne 1) {
                    throw "Expected one colosseum-cli.exe in the archive, found $($found.Count)."
                }
                Copy-Item -LiteralPath $found[0].FullName -Destination $colosseumExe -Force
            } finally {
                Remove-Item -LiteralPath $extractDir -Recurse -Force -ErrorAction SilentlyContinue
            }
        } finally {
            Remove-Item -LiteralPath $archivePath -Force -ErrorAction SilentlyContinue
        }
    } else {
        # No tag yet, so the pin names a local build. This script never checks a
        # revision out in another repository's working tree; it verifies that the
        # build already present is the pinned one, and otherwise says exactly
        # what to run.
        $source = if ($ColosseumSource) { $ColosseumSource } else { $colosseumPin.source.repository }
        if (-not $source -or -not (Test-Path -LiteralPath $source)) {
            throw ("Colosseum source '$source' not found. Clone it, or pass -ColosseumSource, " +
                   "or give $colosseumPinPath an 'archive' naming a published release.")
        }
        $artifact = Join-Path $source $colosseumPin.source.artifact
        $recipe = ("  git -C `"$source`" switch --detach $($colosseumPin.revision)`n" +
                   "  $($colosseumPin.source.build_command)   # in $source")
        if (-not (Test-Path -LiteralPath $artifact)) {
            throw ("No Colosseum build at $artifact. Build the pinned revision, then re-run this " +
                   "script:`n$recipe")
        }
        $artifactHash = Get-HarnessSha256 $artifact
        if ($artifactHash -ne $colosseumPin.sha256) {
            throw ("COLOSSEUM PIN MISMATCH - $artifact is $artifactHash, not the pinned " +
                   "$($colosseumPin.sha256) (revision $($colosseumPin.revision)).`n" +
                   "Build the pinned revision:`n$recipe`n" +
                   "If you mean to measure with a different build, change " +
                   "$colosseumPinPath deliberately and say so in the registration.")
        }
        Copy-Item -LiteralPath $artifact -Destination $colosseumExe -Force
        Write-Host "Staged Colosseum CLI from $artifact"
    }
}
$colosseumInfo = Assert-ColosseumCli -Path $colosseumExe -PinPath $colosseumPinPath -Quiet
Write-Host ("Colosseum CLI staged: $($colosseumInfo.Version), sha256 " +
    "$($colosseumInfo.Sha256), revision $($colosseumPin.revision)")

$bookName = "UHO_Lichess_4852_v1.epd"
$bookDest = Join-Path $booksDir $bookName
if (-not (Test-Path -LiteralPath $bookDest -PathType Leaf)) {
    $bookSourcePath = Join-Path $BookSource $bookName
    if (Test-Path -LiteralPath $bookSourcePath -PathType Leaf) {
        Write-Host "Copying $bookName -> tools/books/ ..."
        Copy-Item -LiteralPath $bookSourcePath -Destination $bookDest -Force
        Write-Host "  SHA-256: $(Get-HarnessSha256 $bookDest)"
    } else {
        Write-Warning "$bookName was not found in '$BookSource'; stage it before SPRT or SPSA."
    }
}

Write-Host ""
Write-Host "============================================================"
Write-Host "  Toolchain setup complete."
Write-Host ""
Write-Host "  Next steps (see tools/colosseum/README.md):"
Write-Host "    1. Build a test binary:"
Write-Host "         ./tools/build_test.ps1 -Suffix <s>            # gate binary"
Write-Host "         ./tools/build_test.ps1 -Suffix <s> -Tune"
Write-Host "    2. Gate a candidate:"
Write-Host "         ./tools/colosseum.ps1 -Mode sprt -EngineA <cand> -EngineB <base>"
Write-Host "             -MaxPairs <cap> -Seed <n> -Dir local/tools/results/<experiment>"
Write-Host "    3. Tune:"
Write-Host "         ./tools/colosseum.ps1 -Mode spsa -Engine <tune> -ConfigGroup <g>"
Write-Host "             -Ceiling <N> -Seed <n> -Dir local/tools/results/<experiment>"
Write-Host "============================================================"

