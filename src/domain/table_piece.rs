use super::ObjectRef;
use facet::Facet;

#[derive(Debug, Facet)]
pub struct TablePiece {
    pub id: u32,
    pub table: u32,
    pub owner: u32,
    pub version: u32,
    pub x: i32,
    pub y: i32,
    pub turns: i32,
    pub kind: String,
    pub title: String,
    pub side: String,
    pub parent: u32,
    pub value: i32,
    pub shared_with: Vec<String>,
}

impl TablePiece {
    pub fn handle(&self) -> ObjectRef {
        ObjectRef {
            id: self.id,
            version: self.version,
        }
    }
}
