//! An impl on a struct without wiring, whose supertrait is a `#[cgp_fn]` trait with two causes.
//!
//! `CanScale` needs `Area` of `Rectangle`, which lacks the field `width` and the trait `Plain`. The
//! headline names `Rectangle` plainly, since it wires nothing, as the headline of a call of `area`
//! does.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110 CGP-E117

use cgp::prelude::*;

pub trait Plain {}

#[cgp_fn]
#[uses(Plain)]
pub fn area(&self, #[implicit] width: f64) -> f64 {
    width * width
}

#[derive(HasField)]
pub struct Rectangle {
    pub name: String,
}

pub trait CanScale: Area {}

impl CanScale for Rectangle {}

fn main() {}
