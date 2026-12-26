//! `#[cgp_auto_dispatch]` payloads of foreign types that hold a lifetime.
//!
//! The variants hold a `&'static str` and a `Cow<'static, str>`, which do not implement `HasArea`.
//! The `help` writes a payload struct for each without the lifetime, as
//! `pub struct Label(pub &str);`, which does not compile.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E105 CGP-E130

use std::borrow::Cow;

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

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Label(&'static str),
    Note(Cow<'static, str>),
}

fn main() {
    let _ = Shape::Circle(Circle).area();
}
