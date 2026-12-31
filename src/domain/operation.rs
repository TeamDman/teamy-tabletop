use super::CardSide;
use super::ItemKind;
use super::ObjectRef;
use eyre::Result;
use eyre::WrapErr;
use eyre::bail;
use std::fs;

/// Logical requests contain no caller ID. The transport supplies credentials.
#[derive(Debug)]
pub enum Operation {
    Login,
    Whoami,
    Show,
    Create {
        lobby: String,
        name: String,
        seat: String,
    },
    OpenTable {
        lobby_id: u32,
        name: String,
        seat: String,
    },
    Invite {
        table: u32,
        guest: String,
        seat: String,
    },
    Join {
        table: u32,
    },
    Dismiss {
        table: u32,
        seat_id: u32,
    },
    Spawn {
        table: u32,
        kind: ItemKind,
        title: String,
        x: i32,
        y: i32,
        side: CardSide,
    },
    Move {
        piece: u32,
        version: u32,
        x: i32,
        y: i32,
    },
    Select {
        table: u32,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    },
    Transform {
        selection: Vec<ObjectRef>,
        dx: i32,
        dy: i32,
        turns: i32,
    },
    Face {
        piece: u32,
        version: u32,
        side: CardSide,
    },
    Share {
        piece: u32,
        version: u32,
        seat: String,
        seat_id: u32,
        grant: bool,
    },
    ImportDeck {
        table: u32,
        title: String,
        file: String,
        x: i32,
        y: i32,
    },
    Draw {
        piece: u32,
        version: u32,
    },
    AddCounter {
        piece: u32,
        version: u32,
        value: i32,
    },
    SetCounter {
        piece: u32,
        version: u32,
        value: i32,
    },
    RemoveCounter {
        piece: u32,
        version: u32,
    },
    Chat {
        table: u32,
        text: String,
    },
}

impl Operation {
    /// Encode the ordered arguments defined by the module's procedure signatures.
    pub fn encode(self) -> Result<(&'static str, String)> {
        use facet_json::to_string;
        Ok(match self {
            Self::Create { lobby, name, seat } => ("create", to_string(&(lobby, name, seat))?),
            Self::OpenTable {
                lobby_id,
                name,
                seat,
            } => ("open_table", to_string(&(lobby_id, name, seat))?),
            Self::Invite { table, guest, seat } => ("invite", to_string(&(table, guest, seat))?),
            Self::Join { table } => ("join_table", to_string(&[table])?),
            Self::Dismiss { table, seat_id } => ("dismiss", to_string(&(table, seat_id))?),
            Self::Spawn {
                table,
                kind,
                title,
                x,
                y,
                side,
            } => (
                "spawn",
                to_string(&(table, kind.wire(), title, x, y, side.wire()))?,
            ),
            Self::Move {
                piece,
                version,
                x,
                y,
            } => ("move_piece", to_string(&(piece, version, x, y))?),
            Self::Transform {
                selection,
                dx,
                dy,
                turns,
            } => {
                let refs: Vec<_> = selection.into_iter().map(|o| (o.id, o.version)).collect();
                ("transform", to_string(&(refs, dx, dy, turns))?)
            }
            Self::Face {
                piece,
                version,
                side,
            } => ("set_face", to_string(&(piece, version, side.wire()))?),
            Self::Share {
                piece,
                version,
                seat,
                seat_id,
                grant,
            } => ("share", to_string(&(piece, version, seat, seat_id, grant))?),
            Self::ImportDeck {
                table,
                title,
                file,
                x,
                y,
            } => {
                let source =
                    fs::read_to_string(file).wrap_err("could not read the deck as UTF-8")?;
                let cards: Vec<String> = source
                    .trim_start_matches('\u{feff}')
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect();
                ("import_deck", to_string(&(table, title, cards, x, y))?)
            }
            Self::Draw { piece, version } => ("draw", to_string(&(piece, version))?),
            Self::AddCounter {
                piece,
                version,
                value,
            } => ("add_counter", to_string(&(piece, version, value))?),
            Self::SetCounter {
                piece,
                version,
                value,
            } => ("set_counter", to_string(&(piece, version, value))?),
            Self::RemoveCounter { piece, version } => {
                ("remove_counter", to_string(&(piece, version))?)
            }
            Self::Chat { table, text } => ("chat", to_string(&(table, text))?),
            Self::Login | Self::Whoami | Self::Show | Self::Select { .. } => {
                bail!("read-only operation has no mutation");
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_carries_each_revision_and_no_actor() {
        let op = Operation::Transform {
            selection: vec![
                ObjectRef { id: 33, version: 2 },
                ObjectRef { id: 17, version: 9 },
            ],
            dx: 8,
            dy: -2,
            turns: 1,
        };
        let (name, body) = op.encode().unwrap();
        assert_eq!(name, "transform");
        assert_eq!(body, "[[[33,2],[17,9]],8,-2,1]");
    }
}
