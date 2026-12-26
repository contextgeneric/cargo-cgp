//! The result of a failing data operation, given where it needs a trait that it does not implement.
//!
//! rustc reports two errors for each call: an `E0308` on the tag, since only one impl applies, and
//! an `E0277` on the whole call, whose result has no `Display`. The second is a mistake of its own.
//! The tool reads both as the cause of the first, so the second is dropped as a repeat.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E110 CGP-E124

use core::fmt::Display;

use cgp::core::field::traits::{BuildField, ExtractField, HasBuilder, HasExtractor};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(u32),
    Square(u64),
}

fn show<T: Display>(_value: T) {}

fn main() {
    show(Person::builder().build_field(PhantomData::<Symbol!("nmae")>, "Alice".to_owned()));

    if let Err(remainder) = Shape::Circle(1)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>)
    {
        show(remainder.extract_field(PhantomData::<Symbol!("Circle")>));
    }
}
