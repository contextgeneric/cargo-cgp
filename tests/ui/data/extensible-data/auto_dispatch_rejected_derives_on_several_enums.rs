//! Rejected derives on several enums: with two bad variants, under `#[derive(CgpVariant)]`, with a
//! type parameter, and inside a function.
//!
//! The tool drops the failure of each call on one of them, and the derives' errors show as rustc
//! wrote them. `#[derive(HasFields)]` accepts the variants of `Slab`, so its call keeps a
//! `[CGP-E003]` for the trait that `Slab` does lack.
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

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
    Line(f64, f64),
}

#[derive(CgpVariant)]
pub enum Tile {
    Circle(Circle),
    Edge(f64, f64),
}

#[derive(HasFields)]
pub enum Slab {
    Circle(Circle),
    Edge(f64, f64),
}

#[derive(CgpData)]
pub enum Pair<T> {
    Circle(T),
    Rect { width: f64, height: f64 },
}

fn main() {
    let _ = Shape::Circle(Circle).area();
    let _ = Tile::Circle(Circle).area();
    let _ = Slab::Circle(Circle).area();
    let _ = Pair::Circle(Circle).area();

    #[derive(CgpData)]
    pub enum Local {
        Circle(Circle),
        Rect { width: f64, height: f64 },
    }
    let _ = Local::Circle(Circle).area();
}
