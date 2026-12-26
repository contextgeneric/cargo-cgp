//! A `#[cgp_auto_dispatch]` payload that holds two more dispatched enums, and gives the associated
//! type another type.
//!
//! `Group<Core>` takes `Unit` from its first variant, which holds the enum `Core`, and `Core` takes
//! it from `Line`, whose `Unit` is `u64`. The macro writes the impls for both enums, so the tool
//! names the mismatch on `Line`, and its `help` names the impl for `Line` to change.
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
pub enum Core {
    Line(Line),
}

#[derive(CgpData)]
pub enum Group<T> {
    First(T),
}

#[derive(CgpData)]
pub enum Shape {
    Dot(Dot),
    Group(Group<Core>),
}

pub fn read(shape: &Shape) {
    let _ = shape.unit();
}

fn main() {}
