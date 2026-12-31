use super::board::board__view as _;
use super::chat_line::chat_line__view as _;
use super::lobby::lobby__view as _;
use super::presence::presence__view as _;
use super::seat::seat__view as _;
use super::snapshot::Snapshot;
use super::stored_piece::piece__view as _;
use super::visible_seat::VisibleSeat;
use super::visible_table::VisibleTable;
use crate::VisiblePiece;
use spacetimedb::ProcedureContext;
use spacetimedb::ViewContext;
use std::collections::BTreeMap;

/// One consistent, caller-only read. Clients never receive another seat's hidden state.
#[spacetimedb::procedure]
fn observe(ctx: &mut ProcedureContext) -> Snapshot {
    ctx.with_tx(|tx| project(&tx.as_read_only()))
}

fn project(ctx: &ViewContext) -> Snapshot {
    let mut state = Snapshot {
        identity: ctx.sender().to_string(),
        tables: vec![],
        seats: vec![],
        pieces: vec![],
        messages: vec![],
    };
    for mine in ctx.db.seat().player().filter(ctx.sender()) {
        let Some(board) = ctx.db.board().id().find(mine.table_id) else {
            continue;
        };
        let Some(lobby) = ctx.db.lobby().id().find(board.lobby_id) else {
            continue;
        };
        let host = mine.id == board.host;
        state.tables.push(VisibleTable {
            id: board.id,
            lobby_id: lobby.id,
            lobby: lobby.name,
            name: board.name,
            host,
            seat_id: mine.id,
            seat: mine.name,
            active: mine.active,
        });
        if !mine.active {
            continue;
        }
        let mut active = BTreeMap::new();
        for seat in ctx.db.seat().table_id().filter(board.id) {
            if seat.active {
                active.insert(seat.id, seat.name.clone());
            }
            if host || seat.active {
                state.seats.push(VisibleSeat {
                    id: seat.id,
                    table_id: board.id,
                    name: seat.name,
                    active: seat.active,
                    connected: seat.active
                        && ctx
                            .db
                            .presence()
                            .player()
                            .filter(seat.player)
                            .next()
                            .is_some(),
                });
            }
        }
        let pieces: BTreeMap<_, _> = ctx
            .db
            .piece()
            .table_id()
            .filter(board.id)
            .map(|piece| (piece.id, piece.state))
            .collect();
        state.pieces.extend(pieces.iter().filter_map(|(&id, p)| {
            VisiblePiece::project(id, board.id, p, mine.id, &active, &pieces)
        }));
        state
            .messages
            .extend(ctx.db.chat_line().table_id().filter(board.id));
    }
    state.tables.sort_by_key(|table| table.id);
    state.seats.sort_by_key(|seat| seat.id);
    state.pieces.sort_by_key(|piece| piece.id);
    state.messages.sort_by_key(|message| message.id);
    state
}
