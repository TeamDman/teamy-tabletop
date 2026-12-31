#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub struct Deck {
    pub title: String,
    pub cards: Vec<String>,
}
