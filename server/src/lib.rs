//! Tabletop state and visibility. Only the Wasm target exports database entry points.
#![forbid(unsafe_code)]
mod card;
mod content;
mod counter;
mod deck;
mod label;
mod piece;
mod pivot;
mod pose;
mod side;
mod visible_piece;

pub use card::Card;
pub use content::Content;
pub use counter::Counter;
pub use deck::Deck;
pub use label::label;
pub use piece::Piece;
pub use pivot::Pivot;
pub use pose::Pose;
pub use side::Side;
pub use visible_piece::VisiblePiece;

// Native tests run the same projection and geometry code without linking the
// database host imports. Integration tests exercise the compiled Wasm module.
#[cfg(target_arch = "wasm32")]
mod authority;
