param(
    [string]$CoreDir,
    [string]$OverlayDir,
    [switch]$SkipLockCheck
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot (Join-Path '..' '..'))).Path
if (-not $OverlayDir) { $OverlayDir = Join-Path (Join-Path $repoRoot 'android') 'core' }
if (-not $CoreDir) { $CoreDir = Join-Path (Split-Path $repoRoot -Parent) 'zapfast-plus-core' }

$overlay = (Resolve-Path -LiteralPath $OverlayDir).Path
$core = (Resolve-Path -LiteralPath $CoreDir).Path
if (-not (Test-Path -LiteralPath $overlay -PathType Container)) {
    throw "Overlay directory not found: $overlay"
}
if (-not (Test-Path -LiteralPath $core -PathType Container)) {
    throw "Upstream checkout not found: $core"
}

if (-not $SkipLockCheck) {
    $lockFile = Join-Path (Join-Path $repoRoot 'android') 'upstream.lock'
    $expected = (Get-Content -LiteralPath $lockFile -Raw).Trim()
    if ($expected -notmatch '^[0-9a-fA-F]{40}$') {
        throw "android/upstream.lock must contain one full 40-character commit SHA"
    }
    $actual = (& git -C $core rev-parse HEAD 2>$null).Trim()
    if ($LASTEXITCODE -ne 0 -or $actual -ne $expected) {
        throw "Upstream checkout HEAD is '$actual', expected '$expected' from android/upstream.lock"
    }
}

$files = Get-ChildItem -LiteralPath $overlay -Recurse -File -Force |
    Where-Object { $_.Name -ne '.gitkeep' }
foreach ($file in $files) {
    $relative = $file.FullName.Substring($overlay.Length).TrimStart([char[]]@('\', '/'))
    $destination = Join-Path $core $relative
    $parent = Split-Path -Parent $destination
    if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
    Copy-Item -LiteralPath $file.FullName -Destination $destination -Force
}

Write-Output "Applied $($files.Count) overlay file(s) to $core"
