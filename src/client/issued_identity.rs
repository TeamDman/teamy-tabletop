use facet::Facet;

/// Transport-only. Do not derive Debug or send this through the output layer.
#[derive(Facet)]
pub(super) struct IssuedIdentity {
    pub identity: String,
    #[facet(sensitive)]
    pub token: String,
}
