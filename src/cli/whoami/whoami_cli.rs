use arbitrary::Arbitrary;
use facet::Facet;

/// Show this authenticated profile’s public identity for invitations.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct WhoamiArgs;
