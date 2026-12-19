param()

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot (Join-Path '..' '..'))).Path
$syncScript = Join-Path $PSScriptRoot 'sync-core.ps1'
$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ('zapfast-sync-core-' + [guid]::NewGuid().ToString('N'))
$overlay = Join-Path $tempRoot 'overlay'
$core = Join-Path $tempRoot 'core'

function Assert-Equal($Expected, $Actual, [string]$Message) {
    if ($Expected -ne $Actual) {
        throw "$Message (expected '$Expected', got '$Actual')"
    }
}

function Assert-FileContent([string]$Path, [string]$Expected) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "Expected file missing: $Path"
    }
    Assert-Equal $Expected (Get-Content -LiteralPath $Path -Raw).TrimEnd("`r", "`n") "Unexpected file content: $Path"
}

try {
    New-Item -ItemType Directory -Force -Path (Join-Path (Join-Path $overlay 'src') 'mobile') | Out-Null
    New-Item -ItemType Directory -Force -Path $core | Out-Null
    Set-Content -LiteralPath (Join-Path $overlay '.gitkeep') -Value 'placeholder'
    Set-Content -LiteralPath (Join-Path $overlay 'Cargo.toml') -Value '[features]'
    Set-Content -LiteralPath (Join-Path (Join-Path (Join-Path $overlay 'src') 'mobile') 'dto.rs') -Value 'pub struct Dto;'
    Set-Content -LiteralPath (Join-Path $core 'Cargo.toml') -Value 'old content'

    & $syncScript -OverlayDir $overlay -CoreDir $core -SkipLockCheck

    Assert-FileContent (Join-Path $core 'Cargo.toml') '[features]'
    Assert-FileContent (Join-Path (Join-Path (Join-Path $core 'src') 'mobile') 'dto.rs') 'pub struct Dto;'
    if (Test-Path -LiteralPath (Join-Path $core '.gitkeep')) {
        throw 'Overlay placeholder .gitkeep must not be copied'
    }
    Write-Output 'sync-core test passed'
}
finally {
    if (Test-Path -LiteralPath $tempRoot) {
        Remove-Item -LiteralPath $tempRoot -Recurse -Force
    }
}
