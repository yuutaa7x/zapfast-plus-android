param(
    [string]$NdkDir,
    [string]$JniLibsDir
)

$ErrorActionPreference = 'Stop'

# ABI -> NDK sysroot triple for libc++_shared.so.
$abis = [ordered]@{
    'arm64-v8a'   = 'aarch64-linux-android'
    'armeabi-v7a' = 'arm-linux-androideabi'
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot (Join-Path '..' '..'))).Path
if (-not $JniLibsDir) {
    $JniLibsDir = Join-Path $repoRoot 'android/app/src/main/jniLibs'
}
if (-not $NdkDir) {
    if ($env:ANDROID_NDK_HOME) {
        $NdkDir = $env:ANDROID_NDK_HOME
    } elseif ($env:ANDROID_HOME) {
        $NdkDir = Join-Path $env:ANDROID_HOME 'ndk/27.2.12479018'
    } else {
        throw 'Set ANDROID_NDK_HOME or pass -NdkDir (for example C:\Android\Sdk\ndk\27.2.12479018)'
    }
}

if (-not (Test-Path -LiteralPath $NdkDir -PathType Container)) {
    throw "NDK directory not found: $NdkDir"
}
$prebuiltRoot = Join-Path $NdkDir 'toolchains/llvm/prebuilt'
$prebuilt = Get-ChildItem -LiteralPath $prebuiltRoot -Directory | Select-Object -First 1
if (-not $prebuilt) {
    throw "NDK prebuilt toolchain not found under $prebuiltRoot"
}
$sysrootLib = Join-Path $prebuilt.FullName 'sysroot/usr/lib'

foreach ($abi in $abis.Keys) {
    $triple = $abis[$abi]
    $source = Join-Path $sysrootLib (Join-Path $triple 'libc++_shared.so')
    if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
        throw "libc++_shared.so not found for $abi ($triple): $source"
    }
    $targetDir = Join-Path $JniLibsDir $abi
    New-Item -ItemType Directory -Force -Path $targetDir | Out-Null
    $destination = Join-Path $targetDir 'libc++_shared.so'
    Copy-Item -LiteralPath $source -Destination $destination -Force
    Write-Output "Copied $abi ($triple) -> $destination"
}
