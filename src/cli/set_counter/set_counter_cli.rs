use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Update the value on a counter by its own ID.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct SetCounterArgs {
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
