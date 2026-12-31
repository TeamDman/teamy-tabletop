use spacetimedb::Identity;

#[spacetimedb::table(accessor = seat, private)]
#[derive(Debug)]
pub struct Seat {
    #[primary_key]
    #[auto_inc]
    pub id: u32,
    #[index(btree)]
    pub table_id: u32,
    #[index(btree)]
    pub player: Identity,
    pub name: String,
    pub active: bool,
    pub revision: u64,
}
