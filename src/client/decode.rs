//! SATS products are positional arrays on the HTTP wire. Keep the mapping here.
use crate::domain::Snapshot;
use crate::domain::TableMessage;
use crate::domain::TablePiece;
use crate::domain::TableSeat;
use crate::domain::TableSummary;
use eyre::Result;
use eyre::eyre;

type WireTable = (u32, u32, String, String, bool, u32, String, bool);
type WireSeat = (u32, u32, String, bool, bool);
type WirePiece = (
    u32,
    u32,
    u32,
    u32,
    (i32, i32, i32),
    String,
    String,
    String,
    u32,
    i32,
    Vec<String>,
);
type WireMessage = (u32, u32, String, String, u32);
type WireSnapshot = (
    String,
    Vec<WireTable>,
    Vec<WireSeat>,
    Vec<WirePiece>,
    Vec<WireMessage>,
);

pub(super) fn snapshot(body: &[u8]) -> Result<Snapshot> {
    let (identity, tables, seats, pieces, messages): WireSnapshot = facet_json::from_slice(body)
        .map_err(|_private_data| eyre!("could not decode the projected tabletop"))?;
    Ok(Snapshot {
        identity,
        tables: tables
            .into_iter()
            .map(
                |(id, lobby_id, lobby, name, host, seat_id, seat, active)| TableSummary {
                    id,
                    lobby_id,
                    lobby,
                    name,
                    host,
                    seat_id,
                    seat,
                    active,
                },
            )
            .collect(),
        seats: seats
            .into_iter()
            .map(|(id, table, name, connected, active)| TableSeat {
                id,
                table,
                name,
                connected,
                active,
            })
            .collect(),
        pieces: pieces
            .into_iter()
            .map(
                |(
                    id,
                    table,
                    owner,
                    version,
                    (x, y, turns),
                    kind,
                    title,
                    side,
                    parent,
                    value,
                    shared_with,
                )| {
                    TablePiece {
                        id,
                        table,
                        owner,
                        version,
                        x,
                        y,
                        turns,
                        kind,
                        title,
                        side,
                        parent,
                        value,
                        shared_with,
                    }
                },
            )
            .collect(),
        messages: messages
            .into_iter()
            .map(|(id, table, author, text, seat_id)| TableMessage {
                id,
                table,
                author,
                text,
                seat_id,
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::snapshot;

    #[test]
    fn reversed_box_selects_only_own_movable_centres_including_edges() {
        let state = snapshot(
            br#"["synthetic",[[3,4,"Club","Round",true,8,"East",true]],[],[
            [9,3,8,7,[200,300,2],"card","A","up",0,0,[]],
            [10,3,7,1,[200,300,0],"card","","down",0,0,[]],
            [11,3,8,1,[200,300,0],"counter","","up",9,5,[]],
            [12,3,8,2,[200,300,0],"card","B","hand",0,0,[]],
            [13,3,8,1,[201,300,0],"token","C","up",0,0,[]]
        ],[]]"#,
        )
        .unwrap();
        assert_eq!(
            state.select(3, 200, 300, 100, 100).unwrap().selection,
            "9@7"
        );
        assert_eq!(
            state.select(2, 0, 0, 500, 500).unwrap_err().to_string(),
            "active seat required"
        );
    }
}
