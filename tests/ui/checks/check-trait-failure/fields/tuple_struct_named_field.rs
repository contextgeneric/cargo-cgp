//! A tuple-struct context reached through an implicit argument that reads a named field.
//!
//! `greet` reads the field `name`, which `Person` lacks. The compiler says that no method is found,
//! and the tool keeps that error, which names neither the field nor the trait's bound. The fix is
//! to give `Person` named fields, since a tuple struct cannot gain one.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
pub fn greet(&self, #[implicit] name: &str) -> String {
    format!("Hello, {name}")
}

#[derive(HasField)]
pub struct Person(pub String);

fn main() {
    let _ = Person(String::new()).greet();
}
