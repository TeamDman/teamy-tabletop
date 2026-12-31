# Authority and client design

## Boundaries

SpacetimeDB is the source of truth for lobbies, seats, invitations, connection presence, objects and messages. Each request derives its actor from `ctx.sender()`. The inviter supplies a guest's public ID and the owner can select a recipient. Neither value authenticates the caller.

The module stores six private tables. Each lobby has an owner. Hosting and invitations bind a player to a seat at a particular table. The set of that player's seats determines the lobbies and tables they can see. An unaccepted invitation gives the recipient its own summary only. The lobby owner can open another table without bringing other players along. The host may dismiss a guest. Hosting alone gives no right to inspect hidden cards or act as the guest.

`observe` returns one consistent snapshot for the authenticated identity. It builds the active seats at each table before projecting its objects. The [projection](../server/src/visible_piece.rs) decides which fields to return. The browser and CLI receive only this result.

| Data | Owner | Other active seat | Invited or outside |
| --- | --- | --- | --- |
| Face-up card or token | Label and pose | Label and pose | Absent |
| Face-down card | Title, pose and grants | Back and pose, title only with grant | Absent |
| Card in hand | Title and grants | Absent unless individually granted | Absent |
| Deck | Public name and count | Public name and count | Absent |
| Counter | Value and parent | Value and parent | Absent |
| Chat | Table history | Table history | Absent |

Counters disappear from every projection while their parent is in hand. Changing a card's side clears its grants. A grant references a seat ID. Both ID and name must match on submission. Reusing a dismissed name gives the new occupant a different ID. Dismissal removes the former seat’s live objects and access-list entries in the same transaction. Historical chat keeps the author’s display name and original seat ID. A withdrawn seat’s name is marked as former in the browser.

The only public view, `my_changes`, maps the current sender to table IDs and that seat's own revision counters. A pending seat gets revision zero. A private hand addition advances only its owner's counter. A grant or revocation advances only the owner's and recipient's counters. Pending invitations notify the host and invitee. A public move notifies every active seat. Only the owner receives the editable version of a piece. Other seats see zero, so a change of private recipients produces no observable version change for them. A connected client receives a revision, then requests a fresh projection over HTTP. The initial subscription also triggers a projection. Deletion notifications cannot carry old card faces because the view has no such field. Rendering, selection and SQL filters never grant access. `mark_present` tracks a persistent connection, and disconnect removes just that connection. Only the first and last such connection change online status. Reading over HTTP does not turn presence on and off.

## Changes and conflicts

The CLI maps Figue arguments to a domain operation, then encodes the [procedure arguments](../src/domain/operation.rs) as positional SATS JSON. The browser calls the same procedures. A transaction checks membership, ownership, versions and positions, applies all edits and advances the affected seats’ revisions together. Failure aborts the transaction. Clients issue one write, then inspect the current projection. The browser serializes projection reads and coalesces queued notices. It cancels pending reads across a disconnect and restores its selected table when possible. Requests receive no automatic retry on ambiguous failure.

A piece has a table, owner seat, version, logical content and a separate board pose. Deck order lives inside the private deck. Drawing pops the top entry and creates a new hand card atomically. Counters are distinct child objects whose projected pose follows the parent. Selection has no server-side privileges or persistent group state. A transform revalidates every member and moves the selection as one transaction.

Full-snapshot reads keep the first implementation auditable. Large collections, long chat histories, frequent updates and high-latency networks will need measurements before introducing deltas or pagination. Rendering uses HTML, CSS and local SVG symbols with a shared logical coordinate system. A native renderer could consume the same typed operations and observations later.

## Credentials and trust

- The development launcher has a separate publisher identity and signing keys in its local application-data directory. It binds only to loopback. Never use the publisher for a player. The test launcher issues fresh keys in a temporary directory and starts an in-memory database.
- Windows CLI profiles use DPAPI with the database name and profile name as additional entropy. `TEAMY_TABLETOP_HOME_DIR` selects an absolute storage directory. Other platforms read a separately issued token from `TEAMY_TABLETOP_DEV_NAME` or `TEAMY_TABLETOP_TEST_NAME`, uppercasing the profile name and replacing hyphens with underscores. On those platforms `login` verifies the supplied token.
- Browser tokens stay in session storage for that origin. WebSockets use a short-lived ticket. Share only the public player ID. A duplicated tab can inherit the same session. Use independent profiles for independent players. The static server exposes an explicit file list, blocks framing and denies microphone and camera access.
- This is a trusted local development setup. It offers no protection against the host operating system, a database administrator, other programs using the same account, browser extensions or an untrusted replacement server. Command arguments may appear in shell history. Development data, chat and the database log persist locally. Keep all runtime artifacts private.
- These checks protect hidden content. Board activity, revision changes, visible object IDs, deck counts and presence can still reveal activity patterns. A recipient can retain an earlier permitted response or screenshot. Revocation changes future observations. It cannot erase information already delivered. There is no shuffle or fairness protocol.

See the SpacetimeDB [HTTP interface](https://spacetimedb.com/docs/http/), [database calls](https://spacetimedb.com/docs/http/database/) and [sender-specific views](https://spacetimedb.com/docs/functions/views/).

## Foundation

The public CLI baseline is [teamy-rust-cli at b2f7e5c](https://github.com/TeamDman/teamy-rust-cli/tree/b2f7e5c31b4ec2db98d97f6e3374f730b53b61ec). The local template also demonstrated shape inspection. Tabletop supplies its own mapping from command arguments to player, snapshot, selection and receipt types. It retains typed Figue and Facet input and output, shape inspection, cancellation, tracing, portable paths, command round-trip tests, lints and Windows manifest support. Desktop presentation, template art, profiling captures and example commands are outside this slice. Build metadata uses the public package URL.

The two additional direct Rust dependencies are [reqwest 0.13.5](https://crates.io/crates/reqwest/0.13.5) for local HTTP and [spacetimedb 2.10.2](https://crates.io/crates/spacetimedb/2.10.2) for the Wasm module. Both disable default features. The HTTP client disables environment proxies, redirects and automatic retries. The pinned public [Figue revision](https://github.com/TeamDman/figue/commit/a4502929ab79bfc2a90e8212d8532bffc57826c5) preserves template shape support. Use the checked-in Cargo lockfile. The web client and local tools have no npm dependencies.

### Dependency review

The initial review covered the pinned [Cargo graph](../Cargo.lock) and the two additions to the template. Both releases were available and unyanked. The upstream projects showed recent maintenance in December 2026. A survey of release activity and open issues found no abandonment signal. A full supply-chain security audit is outside this review.

- [reqwest](https://github.com/seanmonstar/reqwest) is a long-running HTTP client from the Rust HTTP ecosystem. Its registry history starts in 2016 with over a billion aggregate downloads at review time. It is available under MIT or Apache-2.0. It adds HTTP parsing and connection management on top of Tokio. We avoid default TLS and proxy integrations for the loopback client. A public client would require a separately reviewed TLS configuration.
- [SpacetimeDB](https://github.com/clockworklabs/SpacetimeDB) is the module SDK maintained alongside the runtime by Clockwork Labs. Its registry history starts in 2022 with over 430,000 aggregate downloads at review time. The SDK package supplies an Apache-2.0 license file. It brings the Wasm host bindings, type generation and database macros to the server target only. An SDK or runtime change warrants rerunning the positional JSON, permission and live subscription fixtures.
