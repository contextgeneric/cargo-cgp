//! Impls of `#[cgp_auto_dispatch]` traits for an extensible enum and for `String`, which the impls
//! name through associated types.
//!
//! The tool reads the type that `<App as HasShapeType>::Shape` stands for off rustc's message, so
//! the `[CGP-E023]` names `Shape` and removes its impl. For `String`, rustc's notes say that
//! another crate may add an impl, so the report holds the type in a payload struct.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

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
