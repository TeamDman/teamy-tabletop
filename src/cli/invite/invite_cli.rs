use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Offer a named seat to a guest’s public identity.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct InviteArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Public identity from the guest’s whoami or browser.
    #[facet(args::named)]
    pub guest: String,

    /// Seat name at this table.
    #[facet(args::named)]
    pub seat: String,
}
