//! A generic function bounded on a `#[cgp_auto_dispatch]` trait, called with a payload that lacks
//! the trait.
//!
//! `total<T: HasArea>` takes `&T`, and `Square` does not implement `HasArea`. The bound-call anchor
//! types the argument `&square` as `&Square` and walks `Square: HasArea`. The walk descends the
//! trait's blanket impl for enums, whose clauses `Square` can never meet. The tool reports that
//! `Square` does not implement `HasFields` and `HasExtractorRef`, with a help to derive
//! `HasFields`. rustc's headline, ``the trait bound `Square: HasArea` is not satisfied``, names the
//! cause and is gone.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: CGP-E003 CGP-E104 CGP-E123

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
