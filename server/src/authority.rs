mod access;
mod board;
mod chat_line;
mod effect;
mod items;
mod lobby;
mod membership;
mod piece_ref;
mod presence;
mod projection;
mod receipt;
mod seat;
mod snapshot;
mod stored_piece;
mod table_change;
mod visible_seat;
mod visible_table;
use crate::Content;
use crate::Piece;
use crate::Pose;
use crate::Side;
use board::Board;
use chat_line::ChatLine;
use effect::Effect;
use lobby::Lobby;
use presence::Presence;
use presence::presence as _;
use receipt::Receipt;
use seat::Seat;
use seat::seat as _;
use seat::seat__view as _;
use spacetimedb::ProcedureContext;
use spacetimedb::ReducerContext;
use spacetimedb::Table;
use spacetimedb::ViewContext;
use stored_piece::StoredPiece;
use table_change::TableChange;

type Change = Result<Effect, &'static str>;

/// A failed action rolls back all writes. Notify other clients only on commit.
fn commit(ctx: &mut ProcedureContext, action: impl Fn(&ReducerContext) -> Change) -> Receipt {
    let result = ctx.try_with_tx(|tx| {
        let effect = action(tx)?;
        notify(tx, effect.table, effect.recipients.as_deref());
        Ok(effect.id)
    });
    Receipt::from(result)
}

// These are per-recipient invalidations. No other seat's revision advances
// when a hand changes privately or a specific viewer receives a grant.
fn notify(ctx: &ReducerContext, table: u32, recipients: Option<&[u32]>) {
    let seats: Vec<_> = ctx
        .db
        .seat()
        .table_id()
        .filter(table)
        .filter(|s| s.active && recipients.is_none_or(|ids| ids.contains(&s.id)))
        .collect();
    for mut seat in seats {
        // Clients use this cursor only to detect change. Zero means pending.
        seat.revision = seat.revision.wrapping_add(1).max(1);
        ctx.db.seat().id().update(seat);
    }
}

#[spacetimedb::view(accessor = my_changes, public, primary_key = table_id)]
fn my_changes(ctx: &ViewContext) -> Vec<TableChange> {
    ctx.db
        .seat()
        .player()
        .filter(ctx.sender())
        .map(|seat| TableChange {
            table_id: seat.table_id,
            revision: seat.revision,
        })
        .collect()
}

fn connection_changed(ctx: &ReducerContext) {
    let tables: Vec<_> = ctx
        .db
        .seat()
        .player()
        .filter(ctx.sender())
        .filter(|seat| seat.active)
        .map(|seat| seat.table_id)
        .collect();
    for table in tables {
        notify(ctx, table, None);
    }
}

fn present(ctx: &ReducerContext) -> bool {
    ctx.db
        .presence()
        .player()
        .filter(ctx.sender())
        .next()
        .is_some()
}

// HTTP procedures also connect and disconnect. Only the first persistent
// connection and last disconnection change the visible online state.
#[spacetimedb::reducer]
fn mark_present(ctx: &ReducerContext) -> Result<(), &'static str> {
    let id = ctx.connection_id().ok_or("connection required")?;
    if ctx.db.presence().id().find(id).is_none() {
        let was_present = present(ctx);
        ctx.db.presence().insert(Presence {
            id,
            player: ctx.sender(),
        });
        if !was_present {
            connection_changed(ctx);
        }
    }
    Ok(())
}

#[spacetimedb::reducer(client_disconnected)]
fn disconnected(ctx: &ReducerContext) {
    if let Some(id) = ctx.connection_id()
        && ctx.db.presence().id().delete(id)
        && !present(ctx)
    {
        connection_changed(ctx);
    }
}
