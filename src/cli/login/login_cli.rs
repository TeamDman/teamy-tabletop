use arbitrary::Arbitrary;
use facet::Facet;

/// Create a separate protected local player identity for this profile.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct LoginArgs;
