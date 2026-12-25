//! Two impls of a `#[cgp_auto_dispatch]` trait for one payload.
//!
//! Neither one is the macro's blanket impl, and `Circle` is not an extensible type. The overlap is
//! the program's own, so the tool keeps rustc's error.
//!
//! CGP error class: none; plain Rust the tool passes through.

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

impl HasArea for Circle {
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
