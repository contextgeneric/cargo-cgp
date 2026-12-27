//! A tuple-struct context reached through an implicit argument that reads a named field.
//!
//! `greet` reads the field `name`, which `Person` lacks. rustc says that no method is found. The
//! output must name the field, without a hint to add it, since a tuple struct cannot gain a named
//! field.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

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
