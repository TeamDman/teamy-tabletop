#![expect(
    clippy::needless_pass_by_value,
    reason = "SpacetimeDB procedure arguments must be owned, and retriable transactions borrow them"
)]
use super::Change;
use super::Content;
use super::Effect;
use super::Piece;
use super::Pose;
use super::Receipt;
use super::Side;
use super::StoredPiece;
use super::access::member;
use super::access::owned;
use super::commit;
use super::piece_ref::PieceRef;
use super::seat::seat as _;
use super::stored_piece::piece as _;
use crate::Pivot;
use crate::card::Card;
use crate::counter::Counter;
use crate::deck::Deck;
use crate::label;
use spacetimedb::ProcedureContext;
use spacetimedb::ReducerContext;
use spacetimedb::Table;
use std::collections::BTreeSet;
use std::mem;

fn add(ctx: &ReducerContext, table: u32, owner: u32, pose: Pose, content: Content) -> Effect {
    let piece = ctx.db.piece().insert(StoredPiece {
        id: 0,
        table_id: table,
        state: Piece {
            owner,
            version: 1,
            pose,
            content,
        },
    });
    Effect::shared(table, piece.id)
}

fn save(ctx: &ReducerContext, mut piece: StoredPiece) -> Change {
    piece.state.version = piece
        .state
        .version
        .checked_add(1)
        .ok_or("object version exhausted")?;
    let effect = Effect::shared(piece.table_id, piece.id);
    ctx.db.piece().id().update(piece);
    Ok(effect)
}

fn movable(piece: &StoredPiece) -> Result<(), &'static str> {
    match piece.state.content {
        Content::Counter(_) => Err("move the parent object"),
        Content::Card(Card {
            side: Side::Hand, ..
        }) => Err("play the card before moving it"),
        _ => Ok(()),
    }
}

#[spacetimedb::procedure]
fn spawn(
    ctx: &mut ProcedureContext,
    table: u32,
    kind: String,
    title: String,
    x: i32,
    y: i32,
    side: String,
) -> Receipt {
    commit(ctx, |tx| {
        let owner = member(tx, table)?.id;
        let title = label(&title)?;
        let side = Side::parse(&side)?;
        let content = match kind.as_str() {
            "card" => Content::Card(Card {
                title,
                side,
                viewers: vec![],
            }),
            "token" if side == Side::Up => Content::Token(title),
            _ => return Err("expected a card or face-up token"),
        };
        let effect = add(tx, table, owner, Pose::at(x, y)?, content);
        Ok(if side == Side::Hand {
            effect.limited(vec![owner])
        } else {
            effect
        })
    })
}

#[spacetimedb::procedure]
fn move_piece(ctx: &mut ProcedureContext, id: u32, version: u32, x: i32, y: i32) -> Receipt {
    commit(ctx, |tx| {
        let mut piece = owned(tx, id, version)?;
        movable(&piece)?;
        piece.state.pose = Pose {
            turns: piece.state.pose.turns,
            ..Pose::at(x, y)?
        };
        save(tx, piece)
    })
}

#[spacetimedb::procedure]
fn transform(
    ctx: &mut ProcedureContext,
    selection: Vec<PieceRef>,
    dx: i32,
    dy: i32,
    turns: i32,
) -> Receipt {
    commit(ctx, |tx| {
        let mut ids = BTreeSet::new();
        let mut pieces = Vec::new();
        for item in &selection {
            if !ids.insert(item.id) {
                return Err("duplicate object in selection");
            }
            let piece = owned(tx, item.id, item.version)?;
            movable(&piece)?;
            pieces.push(piece);
        }
        let first = pieces.first().ok_or("empty selection")?;
        let table = first.table_id;
        let id = first.id;
        if pieces.iter().any(|p| p.table_id != table) {
            return Err("select objects from one table");
        }
        let pivot = Pivot::for_group(
            first.state.pose,
            pieces.iter().skip(1).map(|p| p.state.pose),
        );
        for mut piece in pieces {
            piece.state.pose = piece.state.pose.transformed(pivot, dx, dy, turns)?;
            save(tx, piece)?;
        }
        Ok(Effect::shared(table, id))
    })
}

#[spacetimedb::procedure]
fn set_face(ctx: &mut ProcedureContext, id: u32, version: u32, side: String) -> Receipt {
    commit(ctx, |tx| {
        let mut piece = owned(tx, id, version)?;
        let Content::Card(Card {
            side: current,
            viewers,
            ..
        }) = &mut piece.state.content
        else {
            return Err("card required");
        };
        let next = Side::parse(&side)?;
        let changed_side = *current != next;
        *current = next;
        let mut recipients = mem::take(viewers);
        recipients.push(piece.state.owner);
        let effect = save(tx, piece)?;
        // Playing a card or putting it away changes the shared board.
        // Resetting grants on the same side is known only to prior viewers.
        Ok(if changed_side {
            effect
        } else {
            effect.limited(recipients)
        })
    })
}

#[spacetimedb::procedure]
fn share(
    ctx: &mut ProcedureContext,
    id: u32,
    version: u32,
    seat: String,
    seat_id: u32,
    grant: bool,
) -> Receipt {
    commit(ctx, |tx| {
        let mut piece = owned(tx, id, version)?;
        let Content::Card(Card { side, viewers, .. }) = &mut piece.state.content else {
            return Err("card required");
        };
        if *side == Side::Up {
            return Err("card is already public");
        }
        let other = tx
            .db
            .seat()
            .id()
            .find(seat_id)
            .filter(|s| {
                s.table_id == piece.table_id
                    && s.active
                    && s.id != piece.state.owner
                    && s.name.eq_ignore_ascii_case(seat.trim())
            })
            .ok_or("another active seat at this table is required")?;
        viewers.retain(|id| *id != other.id);
        if grant {
            viewers.push(other.id);
        }
        let owner = piece.state.owner;
        Ok(save(tx, piece)?.limited(vec![owner, other.id]))
    })
}

#[spacetimedb::procedure]
fn import_deck(
    ctx: &mut ProcedureContext,
    table: u32,
    title: String,
    cards: Vec<String>,
    x: i32,
    y: i32,
) -> Receipt {
    commit(ctx, |tx| {
        let owner = member(tx, table)?.id;
        if cards.is_empty() {
            return Err("deck must contain cards");
        }
        i32::try_from(cards.len()).map_err(|_overflow| "too many cards for a deck count")?;
        let cards = cards
            .iter()
            .rev()
            .map(|line| label(line))
            .collect::<Result<_, _>>()?;
        Ok(add(
            tx,
            table,
            owner,
            Pose::at(x, y)?,
            Content::Deck(Deck {
                title: label(&title)?,
                cards,
            }),
        ))
    })
}

#[spacetimedb::procedure]
fn draw(ctx: &mut ProcedureContext, id: u32, version: u32) -> Receipt {
    commit(ctx, |tx| {
        let mut piece = owned(tx, id, version)?;
        let Content::Deck(Deck { cards, .. }) = &mut piece.state.content else {
            return Err("deck required");
        };
        let title = cards.pop().ok_or("empty deck")?;
        let drawn = add(
            tx,
            piece.table_id,
            piece.state.owner,
            piece.state.pose,
            Content::Card(Card {
                title,
                side: Side::Hand,
                viewers: vec![],
            }),
        );
        save(tx, piece)?;
        Ok(drawn)
    })
}

#[spacetimedb::procedure]
fn add_counter(ctx: &mut ProcedureContext, id: u32, version: u32, value: i32) -> Receipt {
    commit(ctx, |tx| {
        let piece = owned(tx, id, version)?;
        movable(&piece)?;
        Ok(add(
            tx,
            piece.table_id,
            piece.state.owner,
            piece.state.pose,
            Content::Counter(Counter { parent: id, value }),
        ))
    })
}

fn counter_parent(ctx: &ReducerContext, piece: &StoredPiece) -> Result<u32, &'static str> {
    let Content::Counter(Counter { parent, .. }) = &piece.state.content else {
        return Err("counter required");
    };
    let root = ctx
        .db
        .piece()
        .id()
        .find(*parent)
        .filter(|p| p.table_id == piece.table_id && p.state.owner == piece.state.owner)
        .ok_or("parent unavailable")?;
    movable(&root)?;
    Ok(*parent)
}

#[spacetimedb::procedure]
fn set_counter(ctx: &mut ProcedureContext, id: u32, version: u32, value: i32) -> Receipt {
    commit(ctx, |tx| {
        let mut piece = owned(tx, id, version)?;
        let parent = counter_parent(tx, &piece)?;
        piece.state.content = Content::Counter(Counter { parent, value });
        save(tx, piece)
    })
}

#[spacetimedb::procedure]
fn remove_counter(ctx: &mut ProcedureContext, id: u32, version: u32) -> Receipt {
    commit(ctx, |tx| {
        let piece = owned(tx, id, version)?;
        counter_parent(tx, &piece)?;
        tx.db.piece().id().delete(id);
        Ok(Effect::shared(piece.table_id, id))
    })
}

/// Dismissal removes live state, including any counter rows and hand cards.
/// No access list can refer to a former seat, even if names are reused.
pub(super) fn remove_seat_pieces(
    ctx: &ReducerContext,
    table: u32,
    seat: u32,
) -> Result<(), &'static str> {
    let pieces: Vec<_> = ctx.db.piece().table_id().filter(table).collect();
    for mut piece in pieces {
        if piece.state.owner == seat {
            ctx.db.piece().id().delete(piece.id);
        } else if let Content::Card(card) = &mut piece.state.content
            && card.viewers.contains(&seat)
        {
            card.viewers.retain(|&id| id != seat);
            save(ctx, piece)?;
        }
    }
    Ok(())
}
