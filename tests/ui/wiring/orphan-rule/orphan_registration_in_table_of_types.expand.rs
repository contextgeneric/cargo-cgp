#![feature(prelude_import)]
//! A foreign type registered into a foreign namespace that has an entry for a type alone.
//!
//! The tool knows a namespace by an entry for a component or a path, which `TextNamespace` lacks.
//! It takes the impl for one of an ordinary trait, and rustc's error stays.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_a::{GreetHello, TextNamespace};
impl<__Table__> TextNamespace<__Table__> for u8 {
    type Delegate = GreetHello;
}
fn main() {}
