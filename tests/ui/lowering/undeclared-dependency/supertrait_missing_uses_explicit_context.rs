//! A provider in the explicit-context form that omits `#[uses(HasName)]`, which its component
//! requires.
//!
//! `impl<Context> Greeter for Context` names its own context, so rustc's `E0277` is on
//! `Context: HasName`. The tool looks for the reserved `__Context__` alone, and leaves the error
//! with its suggestion of a `HasField` bound.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetExplicit)]
impl<Context> Greeter for Context {
    fn greet(&self) {}
}

fn main() {}
