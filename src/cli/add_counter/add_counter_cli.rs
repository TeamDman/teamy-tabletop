use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Attach a separate counter object to your piece.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct AddCounterArgs {
    /// Object ID from show.
    #[facet(args::named)]
    pub piece: u32,

    /// Current object version from show.
    #[facet(args::named)]
    pub version: u32,

    /// Signed counter value.
    #[facet(args::named)]
    pub value: i32,
}
