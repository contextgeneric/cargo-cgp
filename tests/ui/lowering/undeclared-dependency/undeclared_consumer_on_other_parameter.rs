//! Bodies that call a component's method on another parameter than the context.
//!
//! `GreetGuest` and `welcome` call `guest.greet()`, and `Guest` lacks the bound
//! `Guest: CanGreet`. The tool asks for the name of the item that declares `Guest`. The impl that
//! each macro writes has none, so an internal error follows, and rustc's error is shown with a note
//! on it.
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
