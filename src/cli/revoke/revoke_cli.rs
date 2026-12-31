use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Withdraw a named seat’s private access to this card.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct RevokeArgs {
    /// Object ID from show.
    #[facet(args::named)]
    pub piece: u32,

    /// Current object version from show.
    #[facet(args::named)]
    pub version: u32,

    /// Seat name at this table.
    #[facet(args::named)]
    pub seat: String,

    /// Seat ID from show. Protects against the name being reassigned.
    #[facet(args::named)]
    pub seat_id: u32,
}
