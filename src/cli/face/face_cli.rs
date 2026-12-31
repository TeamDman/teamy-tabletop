use crate::domain::CardSide;
use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Set up, down or private hand state and clear prior reveals.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct FaceArgs {
    /// Object ID from show.
    #[facet(args::named)]
    pub piece: u32,

    /// Current object version from show.
    #[facet(args::named)]
    pub version: u32,

    /// Card visibility. Use up for tokens.
    #[facet(args::named)]
    pub side: CardSide,
}
