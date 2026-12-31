use facet::Facet;

#[derive(Debug, Facet)]
pub struct TableSummary {
    pub id: u32,
    pub lobby_id: u32,
    pub lobby: String,
    pub name: String,
    pub host: bool,
    pub seat_id: u32,
    pub seat: String,
    pub active: bool,
}
