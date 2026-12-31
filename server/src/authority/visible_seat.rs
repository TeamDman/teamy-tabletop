use spacetimedb::SpacetimeType;

#[derive(Debug, SpacetimeType)]
pub(crate) struct VisibleSeat {
    pub id: u32,
    pub table_id: u32,
    pub name: String,
    pub connected: bool,
    pub active: bool,
}
