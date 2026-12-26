//! A tag that names no field of a struct with one field, in several operations on its builder.
//!
//! In each call only one impl applies, so rustc reports an `E0308`: on the tag for `take_field`,
//! for `set` on an optional builder, for a tag that a variable holds, for an index past the only
//! field of a tuple struct, and for a name that is close to none. Where the value has another type
//! too, the `E0308` is on the method's name. None of them says that the struct lacks the field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::field::traits::{BuildField, HasBuilder, TakeField};
use cgp::core::field::types::Index;
use cgp::extra::field::impls::{SetOptional, ToOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

#[derive(CgpData)]
pub struct Label(pub String);

fn main() {
    let person = Person::builder().build_field(PhantomData::<Symbol!("name")>, "Alice".to_owned());
    let _ = person.take_field(PhantomData::<Symbol!("nmae")>);

    let _ = Person::builder()
        .to_optional()
        .set(PhantomData::<Symbol!("naem")>, "Alice".to_owned());

    let tag = PhantomData::<Symbol!("nane")>;
    let _ = Person::builder().build_field(tag, "Alice".to_owned());

    let _ = Label::builder().build_field(PhantomData::<Index<1>>, "Alice".to_owned());

    let _ = Person::builder().build_field(PhantomData::<Symbol!("address")>, "Alice".to_owned());

    let _ = Person::builder().build_field(PhantomData::<Symbol!("nam")>, 5_u8);
}
