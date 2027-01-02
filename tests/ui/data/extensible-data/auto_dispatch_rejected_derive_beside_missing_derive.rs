//! A rejected `#[derive(CgpData)]` on one enum, beside a second enum without the derive whose
//! method is called.
//!
//! Concern: the tool drops a failure whose causes are data traits missing from an enum whose
//! derive rejected a variant, and it could drop `Tile`'s failure as well.
//! Handled: the drop needs the enum to hold a variant that the derive's error covers. `Tile` holds
//! none, so its call keeps `[CGP-E003]`, with the help to add the derives. The derive's error on
//! `Shape` shows as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E123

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
pub enum Tile {
    Circle(Circle),
}
fn main() {
    let _ = Tile::Circle(Circle).area();
}
