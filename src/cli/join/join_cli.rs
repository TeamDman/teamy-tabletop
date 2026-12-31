use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Accept your pending invitation at a table.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct JoinArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,
}
