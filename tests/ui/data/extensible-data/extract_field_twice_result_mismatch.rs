//! The result of a variant's second extraction, given to a function of another type.
//!
//! rustc reports two `E0308`s: one on the tag, since the variant is already ruled out, and one on
//! the argument of the function, which is the whole call or a borrow of it. The second is a mistake
//! of its own. The tool reads both as the variant that is already extracted, so the second is
//! dropped as a repeat of the first.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E124

use cgp::core::field::traits::{ExtractField, HasExtractor};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Circle(u32),
    Square(u64),
}

fn takes_text(_text: String) {}

fn borrows_text(_text: &mut String) {}

fn main() {
    if let Err(remainder) = Shape::Circle(1)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>)
    {
        takes_text(remainder.extract_field(PhantomData::<Symbol!("Circle")>));
    }

    if let Err(remainder) = Shape::Square(1)
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Square")>)
    {
        borrows_text(&mut remainder.extract_field(PhantomData::<Symbol!("Square")>));
    }
}
