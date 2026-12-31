# Teamy Tabletop

A lobby is a place to meet. A table is a separate set of seats, objects and conversations within that lobby. People and programs use the same operations. A bot does not need a window, a pointer, an admin credential or a second executable.

## First playable slice

The steps below are implemented locally. [Verification](verification.md) covers the tested paths and limitations.

1. Start one local SpacetimeDB process with its own data and signing keys. Build the Rust module and CLI from the locked workspace. Keep test and development databases separate.
2. Give each CLI profile and each browser session a distinct local identity. Let a host invite a specific identity to an empty seat. Let the recipient accept. Test outsider access and invitations before exposing card data.
3. Project each table to its seated viewers. Separate logical location and ownership from board coordinates and orientation. Observe an object move from a CLI profile in a connected browser, then issue the same operation in the browser.
4. Add private hands, face-down cards, scoped reveals and revocation. Inspect SQL, subscription updates and reconnects with another authenticated seat. Denied changes must be atomic. Never put a hidden face, deck order or shuffle seed in a public change feed.
5. Add ordered deck imports and draws, attached counters, multi-object manipulation, and typed table chat. Exercise the semantic actions from the CLI and a headless browser. Treat stale selection and lost acknowledgements as recoverable conflicts.

## Later milestones

- Build a deck library with user-selected imports, preview, provenance, deduplication, saved deck names and reimport diffs. Start with plain text. Before adding Archidekt or Scryfall, verify their official access paths, terms, attribution, caching rules and rate limits. Accept explicit user input only. Never enumerate private collections by default. Keep deck definitions separate from live objects and avoid redistributing artwork or private lists.
- Treat speech and text as peer channels. [Voice and avatars](voice.md) describes consent, playback and transport experiments. Add a character creator after we can bind speech animation to actual playback.
- Try optional desktop rendering against the same operations and projections. Qualify it against browser interactions, keyboard access and headless parity before adopting a renderer.
- Evaluate hosting separately. A future browser origin is `tabletop.raddest.ca`. Decide on identity providers, encrypted transport, abuse controls, backups, data retention and cost before any public service or DNS change.

## Boundaries

No rules enforcement, legal-move engine, turn scheduler, card database mirror, public hosting, voice capture, automated player, Bevy dependency or third-party game assets in the first slice. Game-specific rules could consume a player's permitted observations and submit ordinary actions later. Training is a separate concern. Even a trusted player cannot use a renderer to recover information a server never sent. A player who already saw a face can remember it after concealment.

### Design references

[TeamyStyle](https://teamdman.github.io/teamy-docs/teamystyle.html) and [semantic CLI guidance](https://teamdman.github.io/teamy-docs/desktop-window-cli.html) inform the CLI, operation and permission boundaries. Previous physical card experiments separated logical location from pose and drove real players through a puppet harness. Keep those ideas, omit game rules and replay seeds. The room-based map client demonstrated indexed, identity-specific views and reconnects. Separate the static web build, module publication and any eventual infrastructure change.
