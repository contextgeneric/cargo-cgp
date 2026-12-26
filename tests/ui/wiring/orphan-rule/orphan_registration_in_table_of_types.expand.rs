#![feature(prelude_import)]
//! A foreign type registered into a foreign namespace that has an entry for a type alone.
//!
//! The tool knows `TextNamespace` as a namespace by the macro that wrote it, also from another
//! crate, so the registration gets its `[CGP-E022]`.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_a::{GreetHello, TextNamespace};
impl<__Table__> TextNamespace<__Table__> for u8 {
    type Delegate = GreetHello;
}
fn main() {}
