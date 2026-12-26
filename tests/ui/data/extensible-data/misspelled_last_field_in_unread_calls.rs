//! A tag that names no field of a struct with one field, in calls that the tool does not read.
//!
//! The first calls the operation through the trait's path. The second gives the tag to a macro of
//! the program, so the error is at the macro's call and the operation in its definition. The third
//! names the only field of a tuple struct by a digit, which the field's position does not match as
//! a tag. Each keeps rustc's `E0308`, which compares the two tags.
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

#[derive(CgpData)]
pub struct Label(pub String);

macro_rules! build_person {
    ($tag:expr) => {
        Person::builder().build_field($tag, "Alice".to_owned())
    };
}

fn main() {
    let _ = BuildField::build_field(
        Person::builder(),
        PhantomData::<Symbol!("nmae")>,
        "Alice".to_owned(),
    );

    let _ = build_person!(PhantomData::<Symbol!("nmae")>);

    let _ = Label::builder().build_field(PhantomData::<Symbol!("0")>, "Alice".to_owned());
}
