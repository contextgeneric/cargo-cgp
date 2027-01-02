//! A rejected `#[derive(CgpData)]` on one enum, beside another enum of its name without the derive.
//!
//! The call fails on `tiles::Shape`, which derives nothing. The derive's error on `shapes::Shape`
//! does not explain that failure, so the `[CGP-E003]` on `tiles::Shape` shows beside it. The two
//! are told apart by their paths, which rustc prints for types that share a name.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E123

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

#[derive(Clone)]
pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

pub mod shapes {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Shape {
        Circle(super::Circle),
        Rect { width: f64, height: f64 },
    }
}

pub mod tiles {
    pub enum Shape {
        Circle(super::Circle),
    }
}

fn main() {
    let _ = tiles::Shape::Circle(Circle).area();
}
