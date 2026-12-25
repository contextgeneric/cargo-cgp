//! Providers written with `#[cgp_new_provider]`, which takes no `#[uses]`, that lack a bound their
//! component requires.
//!
//! `GreetPlain` names its context `Context`, and the tool leaves rustc's `E0277`. `GreetReserved`
//! names it `__Context__`, as CGP's macros do, so the tool takes the impl for one of theirs. Its
//! `[CGP-E036]` states the mistake, but the help names an attribute that this impl cannot carry.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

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

#[cgp_new_provider]
impl<Context> Greeter<Context> for GreetPlain {
    fn greet(_context: &Context) {}
}

#[cgp_new_provider]
impl<__Context__> Greeter<__Context__> for GreetReserved {
    fn greet(_context: &__Context__) {}
}

fn main() {}
