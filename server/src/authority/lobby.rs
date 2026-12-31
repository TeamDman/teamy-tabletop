use spacetimedb::Identity;

#[spacetimedb::table(accessor = lobby, private)]
#[derive(Debug)]
pub struct Lobby {
    #[primary_key]
    #[auto_inc]
    pub id: u32,
    pub name: String,
    pub owner: Identity,
}
