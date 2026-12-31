# Verification

Run `./check-all.ps1` from a PowerShell session configured as in the [quickstart](../README.md). The script checks nightly formatting, strict Clippy on native targets and the actual Wasm module, Rust tests, JavaScript syntax, geometry and transport ordering, and the full live scenario. After a build, `node tests/integration.mjs` reruns just the live scenario.

The Windows run used Rust 1.100.0, Node.js 26.14.0, PowerShell 7.6.9, Edge 159 headless and SpacetimeDB standalone 2.10.0 with module SDK 2.10.2. The test launcher starts `teamy-tabletop-test` on `127.0.0.1:6179` with a new signing key, in-memory database and separate player profiles. The test page runs on `127.0.0.1:6180`. Both listeners stop at the end. A competing launcher failed without taking over an occupied port. Test credentials and browser state stay in a temporary directory outside this checkout.

## Observed results

| Check | Result |
| --- | --- |
| Rust | 22 tests passed, including Windows profile binding, CLI round trips, cancellation, projection and reversible rotations with odd and even spans |
| JavaScript | 6 tests passed, including scaled coordinates, selection, literal import, endpoint choice, coalesced updates and invalid sessions |
| CLI | All 22 command result shapes resolved offline. Two new, distinct player identities exercised all 22 commands. Host permissions, stale versions, cross-table access, duplicate invitations and ownership violations failed as expected. |
| Transactions | A two-object edit whose second move exceeded the board rolled back the first write. Counter poses followed the parent. Draws preserved top-first order and stayed private. |
| Raw receivers | Two active non-host seats and an outsider attempted all six private tables. All 18 SQL reads and all 18 matching subscriptions were denied. |
| Private notifications | An unaddressed host saw neither a snapshot change nor a revision update during targeted reveals. A new hand card left other seats' revisions unchanged. |
| Authentication | Invalid credentials returned HTTP 401. No token produced an empty guest view. Explicit SQL and subscription filters for an outsider’s target table returned zero rows. |
| Presence | The first connection and last disconnection changed online status. An additional connection and an intermediate disconnect generated no new revision. |
| Live browser | A third identity accepted a CLI invitation. Its board moved after a CLI edit. Pointer and keyboard actions, grouping, counters, draws, reveals and chat reached the CLI. Revocation survived reload and dismissal cleared the table. Reload also preserved a selected sibling table. The page fit a 390-pixel viewport. |

Separately, the development launcher was stopped with `node scripts/local.mjs stop`. Both ports closed. After restart the same two CLI profiles could authenticate, all five synthetic objects were present and the other player still saw only the hidden card's back. The integration tests use distinct ports and do not reset the development table.

## What the receiving clients checked

[The raw transport fixture](../tests/players.mjs) issues fresh non-publisher identities. [The privacy scenario](../tests/privacy.mjs) uses synthetic markers for a face-down title, a hand card, two deck entries and a chat line. It checks the actual procedure responses, SQL replies, subscription errors, wildcard initial subscriptions and incremental inserts and deletes. Each permitted subscription row must contain only the expected table ID and a numeric revision. SQL revision barriers confirm live delivery. A separate update on the outsider's own table proves that connection is active.

A teammate saw the title only after an explicit grant. The host and the unrelated player never acquired that grant. A second connection opened during a reveal saw the permitted hand card. After revocation, closing that socket and opening another one returned a redacted snapshot. Reusing a dismissed seat name failed to revive earlier grants, ownership or a stale reveal request. [The CLI](../tests/cli.mjs) and [browser](../tests/browser-flow.mjs) then exercised the real clients. The [README screenshot](table.webp) uses original synthetic objects and messages.

These are regression checks for the tested protocols and local configuration. They do not prove security against every possible client, host compromise, retention of past observations or traffic analysis. No external service, real deck, microphone, camera, GPU workload or user's existing browser session participates in the tests.
