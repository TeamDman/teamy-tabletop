use super::Selection;
use super::TableMessage;
use super::TablePiece;
use super::TableSeat;
use super::TableSummary;
use eyre::Result;
use eyre::eyre;
use facet::Facet;

#[derive(Debug, Facet)]
pub struct Snapshot {
    pub identity: String,
    pub tables: Vec<TableSummary>,
    pub seats: Vec<TableSeat>,
    pub pieces: Vec<TablePiece>,
    pub messages: Vec<TableMessage>,
}

impl Snapshot {
    pub fn select(
        &self,
        table: u32,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    ) -> Result<Selection> {
        let me = self
            .tables
            .iter()
            .find(|t| t.id == table && t.active)
            .ok_or_else(|| eyre!("active seat required"))?;
        let xs = left.min(right)..=left.max(right);
        let ys = top.min(bottom)..=top.max(bottom);
        let selected = self
            .pieces
            .iter()
            .filter(|p| {
                p.table == table && p.owner == me.seat_id && p.side != "hand" && p.parent == 0
            })
            .filter(|p| xs.contains(&p.x) && ys.contains(&p.y))
            .map(TablePiece::handle)
            .collect();
        Ok(Selection::new(selected))
    }
}
