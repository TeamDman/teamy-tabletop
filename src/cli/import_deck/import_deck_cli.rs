use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Import a UTF-8 file with one card title per line, top card first.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct ImportDeckArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Card face, visible token label or public deck name.
    #[facet(args::named)]
    pub title: String,

    /// Deck file path. Use a plain text list with no quantities.
    #[facet(args::named)]
    pub file: String,

    /// Horizontal centre from 80 to 1120.
    #[facet(args::named)]
    pub x: i32,

    /// Vertical centre from 80 to 680.
    #[facet(args::named)]
    pub y: i32,
}
