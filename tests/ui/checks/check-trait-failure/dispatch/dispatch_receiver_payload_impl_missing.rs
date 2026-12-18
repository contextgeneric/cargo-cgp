//! An enum context wired to `UseDispatch` while one variant's payload lacks the consumer trait.
//!
//! Under receiver dispatch, each payload becomes the context of its own call, so `Shape`'s
//! `UseDispatch` needs `HasArea` on `Circle` and on `Square`. Only `Circle` implements it. rustc
//! names `Square: AreaCalculator<Square>`, but the tool's tree ends at the walk's step for the
//! variant, `` `Enum! { Square(Square) }: __AreaCalculator__method__area<…>` ``, and drops the leaf.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait HasArea {
    fn area(#[dispatch] &self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

delegate_components! {
    Shape {
        AreaCalculatorComponent: UseDispatch,
    }
}

check_components! {
    Shape {
        AreaCalculatorComponent,
    }
}

fn main() {}
