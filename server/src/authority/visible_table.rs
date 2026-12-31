use spacetimedb::SpacetimeType;

#[derive(Debug, SpacetimeType)]
pub(crate) struct VisibleTable {
    pub id: u32,
    pub lobby_id: u32,
    pub lobby: String,
    pub name: String,
    pub host: bool,
    pub seat_id: u32,
    pub seat: String,
    pub active: bool,
}
