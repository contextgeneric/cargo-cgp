//! A field read from an argument whose type is a struct of another crate.
//!
//! `count_items` reads `len`, which is a private field of `Vec`. `greet_titled` reads `title` from
//! a struct of a library that derives `HasField` and has a field `name` alone. The program can
//! change neither struct, so a `help` to derive `HasField` or to add the field asks for an edit
//! that cannot be made. Each block should say that the type is of another crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E110 CGP-E111
//@aux-build: cgp-test-crate-a
//@aux-build: cgp-test-crate-b

use cgp::prelude::*;
use cgp_test_crate_b::Person;

#[cgp_fn]
pub fn count_items<List>(&self, list: &List, #[implicit(in list)] len: &usize) -> usize {
    let _ = list;
    *len
}

#[cgp_fn]
pub fn greet_titled<Guest>(&self, guest: &Guest, #[implicit(in guest)] title: &str) -> String {
    let _ = guest;
    title.to_owned()
}

pub struct App;

pub fn run(app: &App, list: &Vec<u8>, guest: &Person) {
    app.count_items(list);
    app.greet_titled(guest);
}

fn main() {}
