use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Rotate a selection around its bounding box centre and shift it as a group.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct TransformArgs {
    /// Comma-separated ID@VERSION handles from select.
    #[facet(args::named)]
    pub selection: String,

    /// Horizontal translation in board units.
    #[facet(args::named)]
    pub dx: i32,

    /// Vertical translation in board units.
    #[facet(args::named)]
    pub dy: i32,

    /// Clockwise quarter turns. Negative values rotate left.
    #[facet(args::named)]
    pub turns: i32,
}
