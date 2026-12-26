//! A `#[cgp_fn]` that calls an undeclared trait on its context through the guard of a `RefCell`.
//!
//! The compiler looks through the guard for a method, so `#[uses(CanGreet)]` lets the call resolve.
//! The tool looks through references, `Box`, `Rc`, `Arc`, and `Pin` alone, and leaves rustc's error
//! on the guard's type.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use std::cell::RefCell;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_fn]
pub fn greet_borrowed(&self, shared: &RefCell<&Self>) -> u32 {
    shared.borrow().greet()
}

fn main() {}
