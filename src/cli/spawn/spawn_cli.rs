use crate::domain::CardSide;
use crate::domain::ItemKind;
use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Create a card or a face-up token at a table.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct SpawnArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Object kind.
    #[facet(args::named)]
    pub kind: ItemKind,

    /// Card face, visible token label or public deck name.
    #[facet(args::named)]
    pub title: String,

    /// Horizontal centre from 80 to 1120.
    #[facet(args::named)]
    pub x: i32,

    /// Vertical centre from 80 to 680.
    #[facet(args::named)]
    pub y: i32,

    /// Card visibility. Use up for tokens.
    #[facet(args::named)]
    pub side: CardSide,
}
