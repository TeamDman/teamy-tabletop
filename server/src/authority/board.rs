#[spacetimedb::table(accessor = board, private)]
#[derive(Debug)]
pub struct Board {
    #[primary_key]
    #[auto_inc]
    pub id: u32,
    pub lobby_id: u32,
    pub name: String,
    pub host: u32,
}
