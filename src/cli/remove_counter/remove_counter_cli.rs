use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Remove your attached counter by its own ID.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct RemoveCounterArgs {
    /// Object ID from show.
    #[facet(args::named)]
    pub piece: u32,

    /// Current object version from show.
    #[facet(args::named)]
    pub version: u32,
}
