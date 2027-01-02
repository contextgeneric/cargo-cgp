//! A `#[cgp_auto_dispatch]` enum with a payload that is such an enum itself, and gives the
//! associated type another type.
//!
//! The macro takes `Unit` from the first variant, `Dot`, whose `Unit` is `u32`. `Inner` implements
//! `HasUnit` by the macro too, and its `Unit` comes from its own first variant, `Line`, whose
//! `Unit` is `u64`. The program does not write the impl for `Inner`, so the tool names the mismatch
//! on `Line`, and its `help` names the impl for `Line` to change.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E116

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

pub struct Line;

impl HasUnit for Line {
    type Unit = u64;

    fn unit(&self) -> u64 {
        1
    }
}

#[derive(CgpData)]
pub enum Inner {
    Line(Line),
}

#[derive(CgpData)]
pub enum Shape {
    Dot(Dot),
    Inner(Inner),
}

pub fn read(shape: &Shape) {
    let _ = shape.unit();
}

fn main() {}
