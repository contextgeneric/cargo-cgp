//! A field tag misspelled on the builder of a struct with one field.
//!
//! With only the `name` impl to choose from, rustc settles on it and reports the tag argument as an
//! `E0308`, whose note shows the two names. The cause that the data-call anchor finds, the missing
//! field `nmae`, is no state of the builder, so the tool does not take it as what the mismatch
//! means, and leaves the error as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

fn main() {
    let _ = Person::builder().build_field(PhantomData::<Symbol!("nmae")>, "Alice".to_owned());
}
