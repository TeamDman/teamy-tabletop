use spacetimedb::SpacetimeType;

/// One versioned handle in an atomic transform.
#[derive(Debug, SpacetimeType)]
pub(crate) struct PieceRef {
    pub id: u32,
    pub version: u32,
}
