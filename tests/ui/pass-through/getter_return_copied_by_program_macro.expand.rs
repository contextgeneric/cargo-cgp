#![feature(prelude_import)]
//! A program's macro that calls `copy_value` in a method of a trait written by hand.
//!
//! No getter macro wrote the call, so the error is plain Rust. The tool looks for a `copy_value`
//! call of the caret's macro call in a trait's method, whichever macro it is. So it reports a
//! `[CGP-E071]` on `name`, a documented limitation.
//!
//! CGP error class: none; plain Rust the tool passes through.
//!
//! Limitation: cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::functions::copy_value;
pub trait HasName {
    fn name(&self) -> String;
}
pub struct App {
    pub name: String,
}
macro_rules! copy_name {
    ($app:ident) => {
        copy_value(&$app .name)
    };
}
impl HasName for App {
    fn name(&self) -> String {
        let app = self;
        copy_value(&app.name)
    }
}
fn main() {}
