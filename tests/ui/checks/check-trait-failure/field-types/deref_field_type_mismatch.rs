//! A context that gives its fields by `Deref`, two of which have another type than a provider
//! reads.
//!
//! `Rectangle` dereferences to `Size`, which declares `height` and `width` as an `i32`.
//! `ReadHeight` reads the first by value as an `f64`, and `ReadWidth` the second by reference. The
//! tool names the getter `CopyField` for the first. For the second, it takes the type `u8` of the
//! `width` that `Rectangle` declares itself, which nothing reads. Neither message names `Size`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//@quality: usability
//@codes: CGP-E004 CGP-E005 CGP-E101 CGP-E102 CGP-E112 CGP-E116

use core::ops::Deref;

use cgp::prelude::*;

#[cgp_component(HeightReader)]
pub trait CanReadHeight {
    fn read_height(&self) -> f64;
}

#[cgp_component(WidthReader)]
pub trait CanReadWidth {
    fn read_width(&self) -> f64;
}

#[cgp_impl(new ReadHeight)]
impl HeightReader {
    fn read_height(&self, #[implicit] height: f64) -> f64 {
        height
    }
}

#[cgp_impl(new ReadWidth)]
impl WidthReader {
    fn read_width(&self, #[implicit] width: &f64) -> f64 {
        *width
    }
}

#[derive(HasField)]
pub struct Size {
    pub height: i32,
    pub width: i32,
}

pub struct Rectangle {
    pub size: Size,
    pub width: u8,
}

impl Deref for Rectangle {
    type Target = Size;

    fn deref(&self) -> &Size {
        &self.size
    }
}

delegate_components! {
    Rectangle {
        HeightReaderComponent: ReadHeight,
        WidthReaderComponent: ReadWidth,
    }
}

check_components! {
    Rectangle {
        HeightReaderComponent,
        WidthReaderComponent,
    }
}

fn main() {}
