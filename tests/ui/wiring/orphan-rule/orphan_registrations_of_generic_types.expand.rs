#![feature(prelude_import)]
//! Foreign types with a parameter registered into foreign namespaces, by a macro and by hand.
//!
//! A key with a type, a constant, or a lifetime as its parameter has no wording, so each error
//! keeps rustc's text. The impl for `Local<T>` is legal.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_a::{AppNamespace, GreetHello, TextNamespace};
pub struct Local<T>(pub T);
impl<__Table__, T> TextNamespace<__Table__> for Vec<T> {
    type Delegate = GreetHello;
}
impl<T, const N: usize> AppNamespace<()> for [T; N] {
    type Delegate = GreetHello;
}
impl<'a> AppNamespace<()> for &'a str {
    type Delegate = GreetHello;
}
impl<T> AppNamespace<()> for Local<T> {
    type Delegate = GreetHello;
}
fn main() {}
