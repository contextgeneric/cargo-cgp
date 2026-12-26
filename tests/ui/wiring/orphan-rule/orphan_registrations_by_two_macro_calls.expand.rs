#![feature(prelude_import)]
//! Orphan registrations that two calls of one macro of the program write.
//!
//! Both impls stand at one place. The tool takes the one that comes from the macro call that the
//! error is at, so each `[CGP-E022]` names its own key.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp_test_crate_a::{AppNamespace, GreetHello};
macro_rules! register {
    ($key:ty) => {
        impl AppNamespace < () > for $key { type Delegate = GreetHello; }
    };
}
impl AppNamespace<()> for u8 {
    type Delegate = GreetHello;
}
impl AppNamespace<()> for u16 {
    type Delegate = GreetHello;
}
fn main() {}
