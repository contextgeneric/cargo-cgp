//! A builder of a struct without fields and an extractor of an enum without variants, each given
//! where the struct or the enum belongs.
//!
//! `into_builder` takes the struct, and `downcast` the enum. Each block says that a builder or an
//! extractor does not implement the trait, and none asks for a derive on the generated type.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E126

use cgp::core::field::impls::CanDowncast;
use cgp::core::field::traits::{HasBuilder, HasExtractor, IntoBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {}

#[derive(CgpData)]
pub enum Never {}

#[derive(CgpData)]
pub enum Shape {
    Circle(u8),
}

pub fn narrow(shape: Never) {
    let _ = shape.to_extractor().downcast(PhantomData::<Shape>);
}

fn main() {
    let _ = App::builder().into_builder();
}
