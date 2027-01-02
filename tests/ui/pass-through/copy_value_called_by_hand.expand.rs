#![feature(prelude_import)]
//! A program's own call of `copy_value` on a `String`, outside any getter.
//!
//! `copy_value` requires its argument's type to be `Copy`, so rustc reports `String: Copy` at the
//! call, with a note on `copy_value`'s bound. No CGP macro wrote the call, so the tool keeps
//! rustc's error.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::functions::copy_value;
fn main() {
    let name = String::from("a");
    let _ = copy_value(&name);
}
