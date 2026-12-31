#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub struct Card {
    pub title: String,
    pub side: crate::Side,
    pub viewers: Vec<u32>,
}
