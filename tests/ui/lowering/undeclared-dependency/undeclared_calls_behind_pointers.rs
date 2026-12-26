//! `#[cgp_fn]` and `#[cgp_impl]` bodies that call an undeclared trait on the context behind an
//! `Arc`, a `Box`, and an `Rc` of a `Box`.
//!
//! The compiler looks through these pointers for a method, so `#[uses(CanGreet)]` lets each call
//! resolve. The tool compares the whole type of the receiver with the context, and leaves rustc's
//! errors on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use std::rc::Rc;
use std::sync::Arc;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_fn]
#[uses(Clone)]
pub fn greet_shared(&self) -> u32 {
    Arc::new(self.clone()).greet()
}

#[cgp_fn]
pub fn greet_boxed(self: Box<Self>) -> u32 {
    self.greet()
}

#[cgp_impl(new GreetThroughPointers)]
#[uses(Clone)]
impl Greeter {
    fn greet(&self) -> u32 {
        let shared: Rc<Box<Self>> = Rc::new(Box::new(self.clone()));
        (&shared).greet()
    }
}

fn main() {}
