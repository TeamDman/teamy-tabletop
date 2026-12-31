use facet::Facet;

#[derive(Debug, Facet)]
pub struct TableMessage {
    pub id: u32,
    pub table: u32,
    pub author: String,
    pub text: String,
    pub seat_id: u32,
}
