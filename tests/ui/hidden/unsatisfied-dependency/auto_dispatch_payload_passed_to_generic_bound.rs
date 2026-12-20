//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with a payload that lacks
//! the trait.
//!
//! `total<T: HasArea>` takes `&T`, and `Square` does not implement `HasArea`. The bound-call anchor
//! types the argument `&square` as `&Square` and walks `Square: HasArea`. The trait's only impl is
//! its blanket impl for enums, which the struct `Square` can never use. The walk therefore finds no
//! cause below the seed. The tool keeps rustc's diagnostic, which names the cause with
//! ``the trait bound `Square: HasArea` is not satisfied``, and does not blame `Square`'s missing
//! `HasFields` or `HasExtractorRef`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

pub struct Circle;
pub struct Square;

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
    Square(Square),
}

fn total<T: HasArea>(item: &T) -> f64 {
    item.area()
}

fn main() {
    let square = Square;
    let _ = total(&square);
}
