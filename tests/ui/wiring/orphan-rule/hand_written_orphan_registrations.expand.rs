#![feature(prelude_import)]
//! Three hand-written impls of a foreign namespace for foreign keys, each with its own error.
//!
//! A program can write by hand the impl that a registration macro generates. With a foreign type in
//! place of the macro's generic table, rustc reports an `E0117`, whose caret is on the impl itself.
//! So each caret finds its own registration, and the first two are `[CGP-E022]`.
//!
//! The key of the third holds a type parameter. A key with one has no wording as a wiring key, so
//! that error keeps rustc's text.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp_test_crate_a::{AnnouncerComponent, AppNamespace, GreetHello, GreeterComponent};
impl AppNamespace<()> for GreeterComponent {
    type Delegate = GreetHello;
}
impl AppNamespace<()> for AnnouncerComponent {
    type Delegate = GreetHello;
}
impl<T> AppNamespace<()> for Vec<T> {
    type Delegate = GreetHello;
}
fn main() {}
