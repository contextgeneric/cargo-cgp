//! A `#[cgp_auto_dispatch]` payload that is an enum with an impl of its own, which gives the
//! associated type another type.
//!
//! `Plain` does not derive `CgpData`, and the program implements `HasUnit` for it. The type
//! therefore comes from that impl, and not from the payload of `Plain`'s first variant. The tool
//! names the mismatch on `Plain`, and its `help` names the impl to change.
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

pub enum Plain {
    Line(Line),
}

impl HasUnit for Plain {
    type Unit = u64;

    fn unit(&self) -> u64 {
        1
    }
}

#[derive(CgpData)]
pub enum Shape {
    Dot(Dot),
    Plain(Plain),
}

pub fn read(shape: &Shape) {
    let _ = shape.unit();
}

fn main() {}
