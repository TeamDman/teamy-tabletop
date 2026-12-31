use crate::Piece;

#[spacetimedb::table(accessor = piece, private)]
#[derive(Debug)]
pub struct StoredPiece {
    #[primary_key]
    #[auto_inc]
    pub id: u32,
    #[index(btree)]
    pub table_id: u32,
    pub state: Piece,
}
