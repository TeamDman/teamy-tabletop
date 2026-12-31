# Teamy Tabletop

Share a table with people and programs. Move cards and tokens on the felt, draw privately, reveal a card to a specific seat and keep score with attached counters. Players decide the rules. A small Rust module in SpacetimeDB decides who can see or change each object.

The first slice runs on one computer. The browser and the Rust CLI use the same server procedures and projections. You can play from a browser without giving it access to an agent's credentials.

![A shared three-seat table with cards, a deck, a token, an attached counter, a private hand and table chat](docs/table.webp)

## Run locally

The tested setup uses Windows, PowerShell 7.3 or newer, Rust 1.100, the `wasm32-unknown-unknown` target, Node.js 26 and SpacetimeDB standalone **2.10.0**. The Rust SDK is locked to 2.10.2. The browser uses standard web APIs. There is no npm installation, external font, GPU requirement or public server.

1. Install the Rust target with `rustup target add wasm32-unknown-unknown`. Install the pinned standalone binary or point `SPACETIMEDB_STANDALONE` at that executable. On Windows the launcher checks the versioned SpacetimeDB installation under local application data.
2. From the checkout, optionally run `./scripts/use-target.ps1 -Root $cacheRoot` with an existing external cache root. It sets both Cargo build directories for this shell, verifying ownership per checkout. Repeat this in other shells that use the same build.
3. Build and start the local instance.

```powershell
./scripts/build.ps1
node scripts/local.mjs
```

Open [the table](http://127.0.0.1:6178/) and choose **Start a table**. The database listens on `http://127.0.0.1:6177` under `teamy-tabletop-dev`. The launcher publishes the compiled module there, keeps data and signing keys in its own user-local directory and refuses occupied ports. It leaves the SpacetimeDB CLI's default server and identity alone. Stop this session with Ctrl+C or `node scripts/local.mjs stop` from another shell.

## Put two CLI players and the browser at one table

In another PowerShell session using the same Cargo target, run these commands once with fresh profile names. Keep the host profile for the lifetime of the table. On Windows, `login` creates an identity protected by the current user's DPAPI key and refuses to overwrite an existing profile. Use `whoami` to recover an existing public player ID.

```powershell
$build = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
$tt = Join-Path $build.target_directory 'debug/teamy-tabletop.exe'
& $tt --profile north login
$west = & $tt --profile west login | ConvertFrom-Json
$table = & $tt --profile north create --lobby Lantern --name Meadow --seat North | ConvertFrom-Json
& $tt --profile north invite --table $table.id --guest $west.identity --seat West
& $tt --profile west join --table $table.id
$browserId = Read-Host 'Paste the public ID from Player ID in the browser'
& $tt --profile north invite --table $table.id --guest $browserId --seat South
```

Choose **Join** in the browser. Then add a card, move it and inspect the other player's view.

```powershell
$card = & $tt --profile north spawn --table $table.id --kind card --title Meadow --side down --x 380 --y 300 | ConvertFrom-Json
& $tt --profile north move --piece $card.id --version 1 --x 690 --y 420
& $tt --profile west show
& $tt --profile north face --piece $card.id --version 2 --side up
```

The back moves on the board before the title appears. Editing an object requires its current version. Use `show` after a conflict or a lost response. The browser keeps its player token in session storage. Reloading the page preserves the seat. Closing the tab may lose it. Use a persistent CLI host for a table you intend to revisit.

## Development

Run `./check-all.ps1` for formatting, strict lints, Rust and JavaScript tests, both builds, and live checks on dedicated test ports. This also needs nightly rustfmt, Clippy and Edge or Chromium. Set `TABLETOP_BROWSER` to select a browser executable. Headless tests use a new browser profile and a debugging pipe. They never attach to your open tabs.

- [Controls and CLI reference](docs/commands.md)
- [Authority, privacy and implementation decisions](docs/architecture.md)
- [Reproducible checks and limitations](docs/verification.md)
- [Milestones and non-goals](docs/plan.md)
- [Voice and avatar design](docs/voice.md)

Licensed under [MPL-2.0](LICENSE).
