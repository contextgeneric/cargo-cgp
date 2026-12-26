//! Bodies that call a component's method on another parameter than the context.
//!
//! `GreetGuest` and `welcome` call `guest.greet()`, and `Guest` lacks the bound `Guest: CanGreet`.
//! The parameter is one of the impl that the macro writes, so the tool leaves rustc's error. Its
//! last suggestion writes the bound. The one before it, `Guest::greet()`, does not fix the call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_component(Host)]
pub trait CanHost<Guest> {
    fn host(&self, guest: &Guest) -> u32;
}

#[cgp_impl(new GreetGuest)]
impl<Guest> Host<Guest> {
    fn host(&self, guest: &Guest) -> u32 {
        guest.greet()
    }
}

#[cgp_fn]
pub fn welcome<Guest>(&self, guest: &Guest) -> u32 {
    guest.greet()
}

fn main() {}
