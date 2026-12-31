use arbitrary::Arbitrary;
use facet::Facet;

#[derive(Facet, Arbitrary, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
#[facet(rename_all = "kebab-case")]
pub enum CardSide {
    Up,
    Down,
    Hand,
}

impl CardSide {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Hand => "hand",
        }
    }
}
