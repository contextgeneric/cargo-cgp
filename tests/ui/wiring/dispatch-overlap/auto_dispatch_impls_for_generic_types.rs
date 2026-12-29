//! Impls of `#[cgp_auto_dispatch]` traits for types of other crates that take arguments.
//!
//! The `[CGP-E023]` writes each type with its arguments, a lifetime included, and each by its own
//! name, such as `Range<Circle>`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use std::borrow::Cow;

use cgp::prelude::*;

pub struct Circle;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl<T> HasArea for Vec<T> {
    fn area(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasSize {
    fn size(&self) -> f64;
}

impl<'a> HasSize for Cow<'a, str> {
    fn size(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasWeight {
    fn weight(&self) -> f64;
}

impl HasWeight for Box<dyn Fn() -> f64> {
    fn weight(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasDepth {
    fn depth(&self) -> f64;
}

impl HasDepth for core::ops::Range<Circle> {
    fn depth(&self) -> f64 {
        0.0
    }
}

fn main() {}
