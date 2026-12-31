#![expect(
    clippy::needless_pass_by_value,
    reason = "SpacetimeDB procedure arguments must be owned, and retriable transactions borrow them"
)]
use super::Board;
use super::Change;
use super::ChatLine;
use super::Effect;
use super::Lobby;
use super::Receipt;
use super::Seat;
use super::access::host;
use super::access::member;
use super::board::board as _;
use super::chat_line::chat_line as _;
use super::commit;
use super::items::remove_seat_pieces;
use super::lobby::lobby as _;
use super::seat::seat as _;
use crate::label;
use spacetimedb::Identity;
use spacetimedb::ProcedureContext;
use spacetimedb::ReducerContext;
use spacetimedb::Table;
use std::str::FromStr;

fn new_table(ctx: &ReducerContext, lobby_id: u32, name: &str, seat_name: &str) -> Change {
    let mut table = ctx.db.board().insert(Board {
        id: 0,
        lobby_id,
        name: label(name)?,
        host: 0,
    });
    let id = table.id;
    let host = ctx.db.seat().insert(Seat {
        id: 0,
        table_id: id,
        player: ctx.sender(),
        name: label(seat_name)?,
        active: true,
        revision: 0,
    });
    table.host = host.id;
    ctx.db.board().id().update(table);
    Ok(Effect::shared(id, id))
}

#[spacetimedb::procedure]
fn create(
    ctx: &mut ProcedureContext,
    lobby_name: String,
    table_name: String,
    seat_name: String,
) -> Receipt {
    commit(ctx, |tx| {
        let lobby = tx.db.lobby().insert(Lobby {
            id: 0,
            name: label(&lobby_name)?,
            owner: tx.sender(),
        });
        new_table(tx, lobby.id, &table_name, &seat_name)
    })
}

#[spacetimedb::procedure]
fn open_table(
    ctx: &mut ProcedureContext,
    lobby_id: u32,
    table_name: String,
    seat_name: String,
) -> Receipt {
    commit(ctx, |tx| {
        tx.db
            .lobby()
            .id()
            .find(lobby_id)
            .filter(|l| l.owner == tx.sender())
            .ok_or("lobby owner required")?;
        new_table(tx, lobby_id, &table_name, &seat_name)
    })
}

#[spacetimedb::procedure]
fn invite(ctx: &mut ProcedureContext, table: u32, guest: String, name: String) -> Receipt {
    commit(ctx, |tx| {
        let board = host(tx, table)?;
        let guest = guest.trim();
        if guest.len() != 64 {
            return Err("expected a 64-digit guest identity");
        }
        let player = Identity::from_str(guest).map_err(|_hex| "invalid guest identity")?;
        let name = label(&name)?;
        if tx
            .db
            .seat()
            .table_id()
            .filter(table)
            .any(|s| s.player == player || s.name.eq_ignore_ascii_case(&name))
        {
            return Err("identity or seat already in use at this table");
        }
        let seat = tx.db.seat().insert(Seat {
            id: 0,
            table_id: table,
            player,
            name,
            active: false,
            revision: 0,
        });
        Ok(Effect::shared(table, seat.id).limited(vec![board.host]))
    })
}

#[spacetimedb::procedure]
fn join_table(ctx: &mut ProcedureContext, table: u32) -> Receipt {
    commit(ctx, |tx| {
        let mut seat = tx
            .db
            .seat()
            .player()
            .filter(tx.sender())
            .find(|seat| seat.table_id == table && !seat.active)
            .ok_or("invitation required")?;
        seat.active = true;
        let id = seat.id;
        tx.db.seat().id().update(seat);
        Ok(Effect::shared(table, id))
    })
}

/// An evicted player loses access immediately. A re-invite gets a fresh seat ID.
/// Remove its live objects and grants in the same transaction as the seat.
#[spacetimedb::procedure]
fn dismiss(ctx: &mut ProcedureContext, table: u32, seat_id: u32) -> Receipt {
    commit(ctx, |tx| {
        let board = host(tx, table)?;
        let seat = tx
            .db
            .seat()
            .id()
            .find(seat_id)
            .filter(|s| s.table_id == table && s.id != board.host)
            .ok_or("seat unavailable")?;
        let effect = Effect::shared(table, seat.id);
        tx.db.seat().id().delete(seat.id);
        if !seat.active {
            return Ok(effect.limited(vec![board.host]));
        }
        remove_seat_pieces(tx, table, seat.id)?;
        Ok(effect)
    })
}

#[spacetimedb::procedure]
fn chat(ctx: &mut ProcedureContext, table: u32, text: String) -> Receipt {
    commit(ctx, |tx| {
        let author = member(tx, table)?;
        let message = tx.db.chat_line().insert(ChatLine {
            id: 0,
            table_id: table,
            author: author.name,
            text: label(&text)?,
            seat_id: author.id,
        });
        Ok(Effect::shared(table, message.id))
    })
}
