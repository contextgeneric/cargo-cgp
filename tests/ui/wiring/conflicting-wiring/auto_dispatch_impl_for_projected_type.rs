//! Impls of `#[cgp_auto_dispatch]` traits for an extensible enum and for `String`, which the impls
//! name through associated types.
//!
//! The tool reads each type as the impl writes it, such as `<App as HasShapeType>::Shape`. That is
//! no struct, enum, or union, so it keeps rustc's `E0119`. The impl on `Shape` itself in
//! `auto_dispatch_impl_on_enum` gets a `[CGP-E023]`.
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
    type Label;
}

pub struct App;

impl HasShapeType for App {
    type Shape = Shape;
    type Label = String;
}

impl HasArea for <App as HasShapeType>::Shape {
    fn area(&self) -> f64 {
        0.0
    }
}

#[cgp_auto_dispatch]
pub trait HasSize {
    fn size(&self) -> f64;
}

impl HasSize for <App as HasShapeType>::Label {
    fn size(&self) -> f64 {
        0.0
    }
}

fn main() {}
