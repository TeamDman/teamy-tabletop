use arbitrary::Arbitrary;
use facet::Facet;
use figue as args;

/// Rotate one or more objects together by signed quarter turns.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct RotateArgs {
    /// Comma-separated ID@VERSION handles from select.
    #[facet(args::named)]
    pub selection: String,

    /// Clockwise quarter turns. Negative values rotate left.
    #[facet(args::named)]
    pub turns: i32,
}
