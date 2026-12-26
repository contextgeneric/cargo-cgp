//! A `#[cgp_auto_dispatch]` payload that holds two more dispatched enums, and gives the associated
//! type another type.
//!
//! `Group<Core>` takes `Unit` from its first variant, which holds the enum `Core`, and `Core` takes
//! it from `Line`, whose `Unit` is `u64`. The tool names the mismatch on `Group<Core>`. Its `help`
//! says to make that enum's impl give `u32`, although the macro writes the impl.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
