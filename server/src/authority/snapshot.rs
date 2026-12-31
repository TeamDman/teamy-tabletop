use super::ChatLine;
use super::visible_seat::VisibleSeat;
use super::visible_table::VisibleTable;
use crate::VisiblePiece;
use spacetimedb::SpacetimeType;

#[derive(Debug, SpacetimeType)]
pub(crate) struct Snapshot {
    pub identity: String,
    pub tables: Vec<VisibleTable>,
    pub seats: Vec<VisibleSeat>,
    pub pieces: Vec<VisiblePiece>,
    pub messages: Vec<ChatLine>,
}
