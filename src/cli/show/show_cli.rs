use arbitrary::Arbitrary;
use facet::Facet;

/// Read the caller’s current tables, seats, visible objects and messages.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct ShowArgs;
