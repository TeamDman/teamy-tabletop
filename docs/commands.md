# Table controls

Use `teamy-tabletop --profile NAME COMMAND` or `& $tt --profile NAME COMMAND` with the binary resolved in the [quickstart](../README.md). Lowercase ASCII letters, digits and hyphens are valid in local profile names. For scripts, put `--output-format json` before the command or pipe stdout. Help, `--version` and shape inspection such as `teamy-tabletop show --shape` need no login.

The examples below are independent. Substitute IDs and versions from your own `show`. A seat ID identifies an invitation and its accepted seat. A public player ID identifies a signed-in player. A piece ID and version identify the exact object state you intend to change. Only your own pieces expose an editable version. Others display zero.

## Getting seated

| Browser interaction | CLI command and arguments |
| --- | --- |
| Open a new player session | `login` |
| Player ID | `whoami` |
| Inspect tables, seats, objects, hand and chat | `show` |
| Start a table in a new lobby | `create --lobby Lantern --name Meadow --seat North` |
| Start another table in an owned lobby | `open-table --lobby-id 1 --name Coast --seat West` |
| Invite a player | `invite --table 1 --guest PLAYER_ID --seat East` |
| Accept an invitation | `join --table 1` |
| Remove a seat or cancel an invite | `dismiss --table 1 --seat-id 2` |
| Send a table message | `chat --table 1 --text "Your move"` |

The host sends a seat offer to the **public ID** of the intended guest. Guests see a table summary until they accept. Everyone seated at a table can see its chat history. Dismissing an active seat permanently removes its live pieces, counters, decks and reveal grants from play. Messages preserve their original seat IDs. An invitation to one table does not grant access to others in the lobby. Switching tables in the browser filters the same permitted tables returned by `show`.

## Cards, tokens and decks

| Browser interaction | CLI command and arguments |
| --- | --- |
| Add a card | `spawn --table 1 --kind card --title Fern --side down --x 300 --y 300` |
| Add a token | `spawn --table 1 --kind token --title Sun --side up --x 500 --y 300` |
| Import deck | `import-deck --table 1 --title Trail --file deck.txt --x 780 --y 380` |
| Draw from a deck | `draw --piece 3 --version 1` |
| Change a card's visibility | `face --piece 1 --version 1 --side hand` |
| Reveal to a named seat | `reveal --piece 1 --version 2 --seat East --seat-id 2` |
| End the reveal | `revoke --piece 1 --version 3 --seat East --seat-id 2` |

Use `up`, `down` or `hand` for cards. Tokens are face up. Face changes clear previous reveals. A private reveal lets the chosen seat inspect the card without transferring control. The target name and seat ID must both match, even if a name was recently reused. Click a card back to inspect a permitted face. A hand reveal appears in the receiving tray with a **Revealed** label.

The deck input is UTF-8 text, one title per line, top first. Empty lines are ignored. Duplicate titles are allowed. Supply a local file in the CLI or paste text in the browser. There is no URL fetch, quantity parser or automatic shuffle. The deck name and remaining count are public to the table. Drawing creates a new card in the owner's hand and advances the deck version. Playing it returns it to its stored position. Drag it away from the deck to see both.

## Position and counters

| Browser interaction | CLI command and arguments |
| --- | --- |
| Drag a piece | `move --piece 1 --version 1 --x 620 --y 380` |
| Drag a box over your pieces | `select --table 1 --left 100 --top 140 --right 780 --bottom 520` |
| Shift-click to group, then drag or nudge | `transform --selection "1@2,2@1" --dx 20 --dy=-10 --turns 0` |
| Rotate left with Q or right with E | `rotate --selection "1@2,2@1" --turns=-1` |
| Attach a counter | `add-counter --piece 1 --version 2 --value 3` |
| Set a counter, including ±1 | `set-counter --piece 4 --version 1 --value 4` |
| Remove a counter | `remove-counter --piece 4 --version 2` |

The board measures 1200 by 760 units. Origin is top left. Object centres stay within x 80–1120 and y 80–680. Arrow keys nudge by ten units. Box selection tests centres inclusively, skipping other owners, hands and attachments. Escape clears selection. Grouping is a temporary selection. Supply the returned `selection` string or comma-separated `ID@VERSION` pairs. Positive turns are clockwise quarter turns around the selection's bounding-box centre. Rotation precedes translation. On odd spans, reflected axes use the other central coordinate so a reverse turn restores the group. Invalid or stale items abort the entire operation.

A counter has its own ID and version. The browser offsets its badge visually from the parent. Movement follows the parent, and taking a card into a hand conceals its attachments and pauses counter edits until the card returns.

## Automation

Read `show` to reconcile after a denied action or an interrupted connection. Writes return an `id` for the created or changed resource. `draw` returns the new card ID, `add-counter` the new counter ID and `transform` the first selected ID. Versioned writes protect against stale edits. Creation, invitations and chat have no automatic deduplication. Do not blindly repeat a write when its acknowledgement is missing.

`--test-server` explicitly targets the separate integration instance and its own profile namespace. The browser chooses its database from an allowlist of local origins. Neither surface accepts an actor override or an arbitrary database URL.
