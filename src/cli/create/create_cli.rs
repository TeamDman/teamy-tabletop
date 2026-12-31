use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Create a lobby and host its first table.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct CreateArgs {
    /// Name of the new lobby.
    #[facet(args::named)]
    pub lobby: String,

    /// Name of the new table.
    #[facet(args::named)]
    pub name: String,

    /// Seat name at this table.
    #[facet(args::named)]
    pub seat: String,
}
