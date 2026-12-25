#![feature(prelude_import)]
//! An impl of a `#[cgp_auto_dispatch]` trait that declares no method.
//!
//! The macro writes a dispatch walk for each method, so the blanket impl of `Marked` has no walk
//! among its bounds. The tool knows the macro's impl by the walk, and keeps rustc's `E0119`, which
//! names neither the macro nor a fix.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Marked {}
impl<__Variants__> Marked for __Variants__
where
    __Variants__: HasFields,
{}
impl Marked for String {}
fn main() {}
