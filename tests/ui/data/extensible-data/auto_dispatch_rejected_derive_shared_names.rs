//! Rejected `#[derive(CgpData)]`s on enums whose names other enums without the derive share:
//! generic enums in two modules, enums in two functions, and enums in two methods of one trait
//! impl.
//!
//! The tool drops the failure of the first two pairs whole, so nothing tells that `tiles::Shape`
//! and the `Form` of `measure_plain` lack the derive. It keeps both failures in the methods,
//! although the one in `measure_rejected` only restates the derive's error.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E123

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

pub mod shapes {
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Shape<T> {
        Circle(T),
        Rect { width: f64, height: f64 },
    }
}

pub mod tiles {
    pub enum Shape<T> {
        Circle(T),
    }
}

pub fn measure_shapes() {
    let _ = shapes::Shape::Circle(Circle).area();
    let _ = tiles::Shape::Circle(Circle).area();
}

pub fn measure_rejected() {
    #[derive(CgpData)]
    enum Form {
        Circle(Circle),
        Line(f64, f64),
    }
    let _ = Form::Circle(Circle).area();
}

pub fn measure_plain() {
    enum Form {
        Circle(Circle),
    }
    let _ = Form::Circle(Circle).area();
}

pub struct App;

pub trait CanMeasure {
    fn measure_rejected(&self);

    fn measure_plain(&self);
}

impl CanMeasure for App {
    fn measure_rejected(&self) {
        #[derive(CgpData)]
        enum Piece {
            Circle(Circle),
            Rect { width: f64, height: f64 },
        }
        let _ = Piece::Circle(Circle).area();
    }

    fn measure_plain(&self) {
        enum Piece {
            Circle(Circle),
        }
        let _ = Piece::Circle(Circle).area();
    }
}

fn main() {}
