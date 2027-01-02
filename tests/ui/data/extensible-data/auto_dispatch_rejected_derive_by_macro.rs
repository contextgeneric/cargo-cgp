//! A rejected `#[derive(CgpData)]` on an enum that a macro of the program writes, beside one that
//! it writes without the derive.
//!
//! The variants of both enums stand at one place, in the macro's definition. The tool takes `Tile`
//! for a rejected enum too, and drops the failure of its call.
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

macro_rules! shapes {
    ($(#[$attr:meta])* $name:ident) => {
        $(#[$attr])*
        pub enum $name {
            Circle(Circle),
            Rect { width: f64, height: f64 },
        }
    };
}

shapes!(
    #[derive(CgpData)]
    Shape
);
shapes!(Tile);

fn main() {
    let _ = Shape::Circle(Circle).area();
    let _ = Tile::Circle(Circle).area();
}
