//! A bare owned `#[implicit]` `String` argument, reached by a method call rather than a check.
//!
//! A bare owned implicit argument reads through `CopyField`, whose `ValueGetter` impl requires the
//! context's field type to be `Copy`. `App`'s `name` field is a `String`, so calling `greet` fails.
//! The tool leads with `[CGP-E131]`: the field `name` of `App` is read by value, and `String` is
//! not `Copy`. Its help says to borrow the field as `name: &str`, or to clone it with
//! `#[implicit(CloneField)]` and the import.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E131

use cgp::prelude::*;

#[cgp_fn]
pub fn greet(&self, #[implicit] name: String) -> String {
    format!("Hello, {name}!")
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

fn main() {
    let _ = App { name: "a".into() }.greet();
}
