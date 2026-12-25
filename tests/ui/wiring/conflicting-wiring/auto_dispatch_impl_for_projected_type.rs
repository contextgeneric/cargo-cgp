//! An impl of a `#[cgp_auto_dispatch]` trait for an extensible enum that the impl names through an
//! associated type.
//!
//! The impl is for `<App as HasShapeType>::Shape`, which is `Shape`. The tool reads the type as the
//! impl writes it, which is no struct, enum, or union, and keeps rustc's `E0119`. The impl on
//! `Shape` itself in `auto_dispatch_impl_on_enum` gets a `[CGP-E023]`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
}

pub trait HasShapeType {
    type Shape;
}

pub struct App;

impl HasShapeType for App {
    type Shape = Shape;
}

impl HasArea for <App as HasShapeType>::Shape {
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
