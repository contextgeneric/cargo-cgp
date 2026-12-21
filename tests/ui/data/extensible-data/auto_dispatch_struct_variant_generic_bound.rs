//! A rejected `#[derive(CgpData)]` whose enum reaches the `#[cgp_auto_dispatch]` trait through a
//! generic bound.
//!
//! Concern: the follow-on reaches the tool as an `E0277` on the call to `total`, where a method
//! call gives an `E0599`, and its drop could hold for one form only.
//! Handled: the drop reads the resolved causes, whatever the error's code, so this follow-on is
//! dropped too, and the derive's error shows alone.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;
pub struct Circle;
impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
}
fn total<T: HasArea>(items: &[T]) -> f64 {
    items.iter().map(HasArea::area).sum()
}
fn main() {
    let _ = total(&[Shape::Circle(Circle)]);
}
