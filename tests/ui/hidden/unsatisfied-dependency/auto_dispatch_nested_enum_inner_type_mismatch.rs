//! A `#[cgp_auto_dispatch]` payload that is a dispatched enum itself, whose own payloads give the
//! associated type different types.
//!
//! `Group` takes `Unit` from its first variant, `Line`, whose `Unit` is `u64`, and its other
//! payload `Dot` gives `u32`. `Group` therefore lacks `HasUnit`, and so does `Shape`. The tool goes
//! on from `Group` to the dispatch over its own variants, and names the mismatch on `Dot`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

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
pub enum Group {
    Line(Line),
    Dot(Dot),
}

#[derive(CgpData)]
pub enum Shape {
    Line(Line),
    Group(Group),
}

pub fn read(shape: &Shape) {
    let _ = shape.unit();
}

fn main() {}
