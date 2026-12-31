use spacetimedb::SpacetimeType;

/// Deletion payloads may include old rows. Both versions carry only a change notice.
#[derive(Debug, SpacetimeType)]
pub(crate) struct TableChange {
    pub table_id: u32,
    pub revision: u64,
}
