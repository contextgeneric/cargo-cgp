//! A record merged into a builder whose field of the same name has another type.
//!
//! `Half` holds `name` as a `u8`, and `Person` needs a `String`. The headline states both types,
//! but names the generated type of the builder and the associated type of an operation inside
//! `build_from`. It never says that the field is `name`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E005 CGP-E104 CGP-E116

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

#[derive(CgpData)]
pub struct Half {
    pub name: u8,
}

fn main() {
    let _ = Person::builder().build_from(Half { name: 1 });
}
