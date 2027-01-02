//! A tag that names no field of a struct with one field, in several operations on its builder.
//!
//! In each call only one impl applies, so rustc reports an `E0308`: on the tag for `take_field`,
//! for `set` on an optional builder, for a tag that a variable holds, for an index past the only
//! field of a tuple struct, and for a name that is close to none. Each reads as the missing field,
//! with a `help` where a similar one exists. Where the value has another type too, the `E0308` is
//! on the method's name. It names the missing field alone, since the type that the value needs
//! depends on the field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E110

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
