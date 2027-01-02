//! A field tag misspelled on the builder of a struct with one field.
//!
//! With only the `name` impl to choose from, rustc settles on it and reports the tag argument as an
//! `E0308`, which compares two characters of the names. The data-call anchor finds that the struct
//! lacks the field `nmae`, so the headline names it, and the `help` names `name`, as for a struct
//! with more fields.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E110

use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

fn main() {
    let _ = Person::builder().build_field(PhantomData::<Symbol!("nmae")>, "Alice".to_owned());
}
