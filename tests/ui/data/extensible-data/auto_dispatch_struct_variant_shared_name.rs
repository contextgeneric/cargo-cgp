//! A rejected `#[derive(CgpData)]` on an enum whose name another enum shares.
//!
//! Concern: rustc prints a type with its module path when two types share its name, so the call's
//! follow-on names `shapes::Shape`, and a match on the bare name would keep it.
//! Handled: the drop compares the path that rustc prints for the enum, so the follow-on is
//! dropped, and the derive's error shows alone.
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
pub mod shapes {
    use cgp::prelude::*;

    use super::Circle;

    #[derive(CgpData)]
    pub enum Shape {
        Circle(Circle),
        Rect { width: f64, height: f64 },
    }
}
pub mod tiles {
    pub enum Shape {
        Square,
    }
}
fn main() {
    let _ = tiles::Shape::Square;
    let _ = shapes::Shape::Circle(Circle).area();
}
