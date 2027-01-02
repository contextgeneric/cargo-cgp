#![feature(prelude_import)]
//! Calls that need `Copy`, written by the program's own macros outside any trait's method.
//!
//! `title` calls `copy_value` through a macro, and `pair` another function with a `Copy` bound.
//! Neither is a getter, so the tool keeps rustc's errors.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::functions::copy_value;
pub struct App {
    pub name: String,
}
macro_rules! copy_name {
    ($app:ident) => {
        copy_value(&$app .name)
    };
}
pub fn title(app: &App) -> String {
    copy_value(&app.name)
}
fn duplicate<T: Copy>(value: T) -> (T, T) {
    (value, value)
}
macro_rules! twice {
    () => {
        duplicate(String::new())
    };
}
pub fn pair() -> (String, String) {
    duplicate(String::new())
}
fn main() {}
