//! A consumer called on an enum's extractor, whose enum does not wire the component.
//!
//! Concern: the walk re-roots a partial value's forwarded provider lookup at its target. Only a
//! builder's struct had a fixture, while an extractor's target is an enum. Handled: an extractor
//! forwards every component to `Shape`, as a builder forwards to its struct. The lookup's provider
//! obligation therefore re-roots there too. The tree's consumer hop names the extractor of `Shape`
//! in words. The block leads with
//! ``[CGP-E001] missing wiring for `DescriberComponent` on `Shape` ``, with the help to wire it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::core::field::traits::HasExtractor;
use cgp::prelude::*;

pub struct Circle;

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> String;
}

fn main() {
    let shape = Shape::Circle(Circle);
    let _ = shape.to_extractor().describe();
}
