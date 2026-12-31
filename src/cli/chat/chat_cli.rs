use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Post a text message to a table where you are seated.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct ChatArgs {
    /// Table ID from show or create.
    #[facet(args::named)]
    pub table: u32,

    /// Single-line message.
    #[facet(args::named)]
    pub text: String,
}
