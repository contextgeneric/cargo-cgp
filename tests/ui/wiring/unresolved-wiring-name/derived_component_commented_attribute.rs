//! A provider header under a conditional attribute, below a comment that spells a provider
//! attribute.
//!
//! The tool looks for the attribute to edit in the text above the impl, comments included.
//! `SquareArea`'s own stands inside `cfg_attr`, where the search does not find it, so the fix of
//! `[CGP-E070]` names the component in the doc comment, where it has no effect.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: AreaCalculatorComponent<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct Square;

/// A provider under #[cgp_provider], unless the crate is tested.
pub struct SquareArea;

#[cfg_attr(not(test), cgp_provider)]
impl<Context> AreaCalculator<Context, Square> for SquareArea {
    fn area(_context: &Context, _shape: &Square) -> f64 {
        1.0
    }
}

fn main() {}
