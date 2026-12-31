use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Host another independent table in a lobby you own.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct OpenTableArgs {
    /// Lobby ID from show.
    #[facet(args::named)]
    pub lobby_id: u32,

    /// Name of the new table.
    #[facet(args::named)]
    pub name: String,

    /// Seat name at this table.
    #[facet(args::named)]
    pub seat: String,
}
