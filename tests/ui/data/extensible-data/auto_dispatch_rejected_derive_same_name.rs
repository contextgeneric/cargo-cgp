//! A rejected `#[derive(CgpData)]` on one enum, beside another enum of its name without the derive.
//!
//! The call fails on `tiles::Shape`, which derives nothing. The tool drops a failure on an enum
//! whose name is a rejected one's, without its module. So only the derive's error on
//! `shapes::Shape` shows, and the call's error comes up once that one is fixed.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
