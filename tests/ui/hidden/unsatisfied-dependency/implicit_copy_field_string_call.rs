//! A bare owned `#[implicit]` `String` argument, reached by a method call rather than a check.
//!
//! A bare owned implicit argument reads through `CopyField`, whose `ValueGetter` impl requires the
//! context's field type to be `Copy`. `App`'s `name` field is a `String`, so calling `greet` fails,
//! and the tool reports "the trait bound `String: Copy` is not satisfied" through `CopyField`'s
//! `ValueGetter`, without saying to borrow the argument as `&str` or to clone it with
//! `#[implicit(CloneField)]`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E117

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
