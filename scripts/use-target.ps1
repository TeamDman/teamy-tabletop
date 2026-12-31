#requires -Version 7.3
# Optional checkout-local build cache. Only changes this PowerShell process.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Root)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$manifest = cargo locate-project --workspace --message-format plain --manifest-path (Join-Path $PSScriptRoot '../Cargo.toml')
$manifest = node -e "process.stdout.write(require('node:fs').realpathSync.native(process.argv[1]))" -- $manifest
$identity = if ($IsWindows) { $manifest.Replace('/', '\').ToUpperInvariant() } else { $manifest }
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData(
    [Text.Encoding]::UTF8.GetBytes($identity)
)).Substring(0, 16).ToLowerInvariant()
$name = (Split-Path (Split-Path $manifest -Parent) -Leaf) -replace '[^A-Za-z0-9._-]', '-'
$target = Join-Path (Resolve-Path -LiteralPath $Root).Path "$name--$hash"
$marker = Join-Path $target '.workspace-manifest'
if (-not (Test-Path -LiteralPath $target)) {
    New-Item -ItemType Directory -Path $target | Out-Null
    [IO.File]::WriteAllText($marker, $manifest)
}
if (-not (Test-Path -LiteralPath $marker -PathType Leaf) -or [IO.File]::ReadAllText($marker).Trim() -ne $manifest) {
    throw 'Build directory belongs to a different checkout or has no owner marker.'
}
$previousTarget = $env:CARGO_TARGET_DIR
$previousBuild = $env:CARGO_BUILD_BUILD_DIR
try {
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_BUILD_BUILD_DIR = $target
    $metadata = cargo metadata --manifest-path $manifest --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($metadata.target_directory -ne $target -or $metadata.build_directory -ne $target) {
        throw 'Cargo did not resolve both build paths to this checkout.'
    }
} catch {
    $env:CARGO_TARGET_DIR = $previousTarget
    $env:CARGO_BUILD_BUILD_DIR = $previousBuild
    throw
}
Write-Host "Build directory $target"
