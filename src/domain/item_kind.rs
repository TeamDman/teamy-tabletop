use arbitrary::Arbitrary;
use facet::Facet;

#[derive(Facet, Arbitrary, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
#[facet(rename_all = "kebab-case")]
pub enum ItemKind {
    Card,
    Token,
}

impl ItemKind {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Token => "token",
        }
    }
}
