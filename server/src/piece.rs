use crate::Content;
use crate::Pose;

/// The same object model is projected in the Wasm module and native tests.
#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub struct Piece {
    pub owner: u32,
    pub version: u32,
    pub pose: Pose,
    pub content: Content,
}
