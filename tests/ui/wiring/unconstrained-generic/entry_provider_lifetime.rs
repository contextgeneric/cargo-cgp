//! A per-entry generic beside lifetimes, one of the context and one that the provider is given.
//!
//! The `[CGP-E019]` names the context with its lifetime, as `Person<'a>`, and the provider as the
//! entry writes it, `Named<'static, T>`. Neither lifetime is a parameter that the key leaves out.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Named<'a, T>(pub PhantomData<(&'a (), T)>);

#[cgp_provider]
impl<'a, T, Context> Greeter<Context> for Named<'a, T> {
    fn greet(_context: &Context) {}
}

pub struct Person<'a>(pub &'a str);

delegate_components! {
    <'a> Person<'a> {
        <T> GreeterComponent: Named<'static, T>,
    }
}

fn main() {}
