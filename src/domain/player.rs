use facet::Facet;

#[derive(Debug, Facet)]
pub struct Player {
    pub profile: String,
    pub identity: String,
}
