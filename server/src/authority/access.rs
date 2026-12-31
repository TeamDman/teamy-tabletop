use super::Board;
use super::Seat;
use super::StoredPiece;
use super::board::board as _;
use super::seat::seat as _;
use super::stored_piece::piece as _;
use spacetimedb::ReducerContext;

pub(crate) fn member(ctx: &ReducerContext, table: u32) -> Result<Seat, &'static str> {
    ctx.db
        .seat()
        .player()
        .filter(ctx.sender())
        .find(|seat| seat.table_id == table && seat.active)
        .ok_or("active seat required")
}

pub(crate) fn host(ctx: &ReducerContext, table: u32) -> Result<Board, &'static str> {
    let seat = member(ctx, table)?;
    ctx.db
        .board()
        .id()
        .find(table)
        .filter(|board| board.host == seat.id)
        .ok_or("host seat required")
}

pub(crate) fn owned(
    ctx: &ReducerContext,
    id: u32,
    version: u32,
) -> Result<StoredPiece, &'static str> {
    let piece = ctx
        .db
        .piece()
        .id()
        .find(id)
        .filter(|p| member(ctx, p.table_id).is_ok_and(|s| s.id == p.state.owner))
        .ok_or("object unavailable")?;
    if piece.state.version != version {
        return Err("stale object version, refresh the table");
    }
    Ok(piece)
}
