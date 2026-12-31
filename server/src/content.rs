use crate::card::Card;
use crate::counter::Counter;
use crate::deck::Deck;

/// Only the private storage schema contains card labels and ordered deck contents.
#[cfg_attr(target_arch = "wasm32", derive(spacetimedb::SpacetimeType))]
#[derive(Debug)]
pub enum Content {
    Card(Card),
    Deck(Deck),
    Token(String),
    Counter(Counter),
}
