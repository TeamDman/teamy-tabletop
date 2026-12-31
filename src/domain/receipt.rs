use facet::Facet;

/// A successful command names the affected resource. Refresh for its current version.
#[derive(Debug, Facet)]
pub struct Receipt {
    pub id: u32,
}
