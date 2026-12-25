//! `#[cgp_impl]` headers that name the consumer trait, for each kind of provider and with a context
//! that the header names.
//!
//! The tool words the mistake for a struct or an enum of the program. It leaves rustc's errors on
//! the others. The header of `GreetExplicit` names its context, so the impl lacks the parameter by
//! which the tool knows a `#[cgp_impl]`. `GreetAlias` is an alias of the provider and not a type of
//! its own. `GreetMissing` is not declared, which is `[CGP-E038]`, and the header's mistake stays
//! beside it.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E032 CGP-E038

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub enum GreetEnum {}

#[cgp_impl(GreetEnum)]
impl CanGreet {
    fn greet(&self) {}
}

#[cgp_impl(new GreetExplicit)]
impl<Context> CanGreet for Context {
    fn greet(&self) {}
}

pub struct GreetHello;

pub type GreetAlias = GreetHello;

#[cgp_impl(GreetAlias)]
impl CanGreet {
    fn greet(&self) {}
}

#[cgp_impl(GreetMissing)]
impl CanGreet {
    fn greet(&self) {}
}

fn main() {}
