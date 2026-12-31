#requires -Version 7.3
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    cargo build --locked --release --target wasm32-unknown-unknown -p teamy-tabletop-server
    cargo build --locked -p teamy-tabletop
} finally {
    Pop-Location
}
