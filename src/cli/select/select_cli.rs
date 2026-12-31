use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Box select your movable objects by their centres.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct SelectArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Box start x coordinate.
    #[facet(args::named)]
    pub left: i32,

    /// Box start y coordinate.
    #[facet(args::named)]
    pub top: i32,

    /// Box end x coordinate.
    #[facet(args::named)]
    pub right: i32,

    /// Box end y coordinate.
    #[facet(args::named)]
    pub bottom: i32,
}
