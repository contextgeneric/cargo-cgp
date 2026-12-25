//! Providers that are not declared, in the shapes that the tool leaves to rustc.
//!
//! The tool finds a wired value or a `#[cgp_impl]` provider by the whole type at its place. rustc
//! reports a provider with arguments, `ScaledGreet<GreetHello>` or `GreetTimes<u32>`, at its name
//! alone, so neither is found. It knows a `#[cgp_impl]` by the context parameter that the macro
//! inserts, which the header of `GreetExplicit` names itself, and an impl under `#[cgp_provider]`
//! has none. Each keeps rustc's `E0425`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Person;

delegate_components! {
    Person {
        GreeterComponent: ScaledGreet<GreetHello>,
    }
}

#[cgp_impl(GreetTimes<u32>)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(GreetExplicit)]
impl<Context> Greeter for Context {
    fn greet(&self) {}
}

#[cgp_provider]
impl<Context> Greeter<Context> for GreetRaw {
    fn greet(_context: &Context) {}
}

fn main() {}
