//! Provider-trait impls without `#[cgp_provider]`, for each kind of provider, and a trait of the
//! program that asks for the same marker.
//!
//! `GreetEnum` is an enum, and `SayGoodbye` has its marker for another component alone. Both are
//! `[CGP-E039]`. The tool words the mistake for a struct, an enum, or a union by its own name, so a
//! tuple, `u32`, and an alias keep the `[CGP-E002]` of the text rewrite. `Marked` is an ordinary
//! trait with `IsProviderFor` as its supertrait, so an impl of it is no provider's.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002 CGP-E039

use cgp::core::component::IsProviderFor;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanLeave {
    fn leave(&self);
}

pub enum GreetEnum {}

impl<Context> Greeter<Context> for GreetEnum {
    fn greet(_context: &Context) {}
}

#[cgp_impl(new SayGoodbye)]
impl Farewell {
    fn leave(&self) {}
}

impl<Context> Greeter<Context> for SayGoodbye {
    fn greet(_context: &Context) {}
}

impl<Context> Greeter<Context> for (u8, u8) {
    fn greet(_context: &Context) {}
}

impl<Context> Greeter<Context> for u32 {
    fn greet(_context: &Context) {}
}

pub struct GreetHello;

pub type GreetAlias = GreetHello;

impl<Context> Greeter<Context> for GreetAlias {
    fn greet(_context: &Context) {}
}

pub struct OwnKey;

pub trait Marked: IsProviderFor<OwnKey, (), ()> {}

pub struct Unrelated;

impl Marked for Unrelated {}

fn main() {}
