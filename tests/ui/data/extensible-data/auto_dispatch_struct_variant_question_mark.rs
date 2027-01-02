//! A rejected `#[derive(CgpData)]` whose enum's fallible method is called with `?`.
//!
//! Concern: the tool drops the call's failure as the derive's follow-on, and a `?`-operator error
//! on the same call could then stay, since a dropped failure records no span for the `?` stage.
//! Handled: the method is not found on `Shape`, so the call has an error type, and rustc reports no
//! `?` error after it. The derive's error shows alone.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;
pub struct Circle;
impl HasArea for Circle {
    fn area(&self) -> Result<f64, String> {
        Ok(3.0)
    }
}
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> Result<f64, String>;
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rect { width: f64, height: f64 },
}
fn main() -> Result<(), String> {
    let _ = Shape::Circle(Circle).area()?;
    Ok(())
}
