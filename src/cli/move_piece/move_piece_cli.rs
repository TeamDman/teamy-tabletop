use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Move your object to an absolute board position.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct MoveArgs {
    /// Object ID from show.
    #[facet(args::named)]
    pub piece: u32,

    /// Current object version from show.
    #[facet(args::named)]
    pub version: u32,

    /// Horizontal centre from 80 to 1120.
    #[facet(args::named)]
    pub x: i32,

    /// Vertical centre from 80 to 680.
    #[facet(args::named)]
    pub y: i32,
}
