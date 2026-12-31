use facet::Facet;

#[derive(Debug, Facet)]
pub struct TableSeat {
    pub id: u32,
    pub table: u32,
    pub name: String,
    pub connected: bool,
    pub active: bool,
}
