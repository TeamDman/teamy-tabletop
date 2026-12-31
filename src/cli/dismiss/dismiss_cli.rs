use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Remove a guest and their live objects and reveals, or cancel an invitation.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct DismissArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Seat ID from show.
    #[facet(args::named)]
    pub seat_id: u32,
}
