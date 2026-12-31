#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub struct Counter {
    pub parent: u32,
    pub value: i32,
}
