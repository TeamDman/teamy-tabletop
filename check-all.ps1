#requires -Version 7.3
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location -LiteralPath $PSScriptRoot
try {
    rustup run nightly cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets --all-features --no-deps -- -D warnings
    cargo clippy --locked -p teamy-tabletop-server --target wasm32-unknown-unknown --release --no-deps -- -D warnings
    cargo test --locked --workspace
    foreach ($source in Get-ChildItem -File -Path 'web/*.mjs', 'scripts/*.mjs', 'tests/*.mjs') {
        node --check $source.FullName
    }
    node --test tests/geometry.test.mjs tests/transport.test.mjs
    & ./scripts/build.ps1
    node tests/integration.mjs
} finally {
    Pop-Location
}
