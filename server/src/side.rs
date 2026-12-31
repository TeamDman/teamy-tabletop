/// Logical location is independent of the last position on the shared surface.
#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Up,
    Down,
    Hand,
}

impl Side {
    /// # Errors
    /// Rejects unknown visibility values.
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            "hand" => Ok(Self::Hand),
            _ => Err("expected up, down or hand"),
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Hand => "hand",
        }
    }
}
