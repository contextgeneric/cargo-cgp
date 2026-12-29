//! An impl of another crate's `#[cgp_auto_dispatch]` trait for an extensible enum.
//!
//! The macro's blanket impl is in the crate that declares `HasShape`, so rustc's `E0119` marks the
//! program's impl alone, and describes the blanket impl by its bounds on hidden traits. The
//! `[CGP-E023]` names the macro in their place, and its help removes the impl.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@aux-build: cgp-test-dispatch-traits
//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;
use cgp_test_dispatch_traits::HasShape;

pub struct Circle;

impl HasShape for Circle {
    fn area(&self) -> f64 {
        3.0
    }

    fn scale(&mut self, _factor: f64) {}

    fn into_name(self) -> &'static str {
        "circle"
    }

    fn label(&self, prefix: &str) -> String {
        prefix.to_owned()
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
}

impl HasShape for Shape {
    fn area(&self) -> f64 {
        0.0
    }

    fn scale(&mut self, _factor: f64) {}

    fn into_name(self) -> &'static str {
        "shape"
    }

    fn label(&self, prefix: &str) -> String {
        prefix.to_owned()
    }
}

fn main() {}
