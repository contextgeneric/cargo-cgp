//! A `#[cgp_auto_dispatch]` trait with an associated type, which the payload of the first variant
//! lacks.
//!
//! The macro takes `Unit` from the first variant through a hidden helper trait,
//! `__CgpDispatchType__HasUnit__Unit`. `Square` lacks `HasUnit`, so the helper is not implemented
//! either. The tool reaches the missing trait on both ways and words it differently on each: as the
//! bound `Square: HasUnit`, and as the payload that lacks the trait. The headline therefore states
//! neither.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E117 CGP-E130

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasUnit {
    type Unit;

    fn unit(&self) -> Self::Unit;
}

pub struct Dot;

impl HasUnit for Dot {
    type Unit = u32;

    fn unit(&self) -> u32 {
        1
    }
}

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Square(Square),
    Dot(Dot),
}

pub fn read(shape: &Shape) {
    let _ = shape.unit();
}

fn main() {}
