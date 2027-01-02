//! A `#[cgp_auto_dispatch]` trait method taking a `Cow<str>` with its lifetime elided.
//!
//! The walk keeps each method's arguments as the trait writes them. The argument's hidden lifetime
//! therefore stays elided, and the method compiles. A return type that hides its lifetime still
//! fails (`auto_dispatch_hidden_return_lifetime`). The program compiles clean, so the snapshot of
//! cargo-cgp's output is empty.

use std::borrow::Cow;

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait CanLabel {
    fn label(&self, prefix: Cow<str>) -> String;
}

pub struct Circle;

impl CanLabel for Circle {
    fn label(&self, prefix: Cow<str>) -> String {
        format!("{prefix} circle")
    }
}

#[derive(CgpVariant)]
pub enum Shape {
    Circle(Circle),
}

fn main() {
    let name = String::from("a");
    assert_eq!(Shape::Circle(Circle).label(Cow::Borrowed(&name)), "a circle");
}
