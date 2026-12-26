//! A misspelled tag on the builder of a struct with one field, whose result has another type too.
//!
//! rustc reports two `E0308`s for the call: one on the tag, since only the `name` impl applies, and
//! one on the whole call, whose result is a builder and not a `u32`. Each is a mistake of its own,
//! and both have to stay in the output.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

fn main() {
    let _: u32 = Person::builder().build_field(PhantomData::<Symbol!("nmae")>, "Alice".to_owned());
}
