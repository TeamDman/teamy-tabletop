use spacetimedb::ConnectionId;
use spacetimedb::Identity;

#[spacetimedb::table(accessor = presence, private)]
#[derive(Debug)]
pub struct Presence {
    #[primary_key]
    pub id: ConnectionId,
    #[index(btree)]
    pub player: Identity,
}
