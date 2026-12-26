//! A lifetime that only the provider names, in a `#[default_impl]` and in a `cgp_namespace!` entry.
//!
//! `ShowRef<'a>` names the lifetime, and the registration for `String` cannot. The help of the
//! `[CGP-E018]` therefore asks for one lifetime, such as `ShowRef<'static>`. The entry of
//! `ShopNamespace` registers no `#[default_impl]`, so it gets the `[CGP-E019]` of an entry, whose
//! help asks for one lifetime too.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E018 CGP-E019

use core::marker::PhantomData;

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

pub struct ShowRef<'a>(pub PhantomData<&'a ()>);

#[cgp_impl(ShowRef<'a>)]
#[default_impl(String in DefaultImpls1<ShowImplComponent>)]
impl<'a> ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetRef<'a>(pub PhantomData<&'a ()>);

#[cgp_provider]
impl<'a, Context> Greeter<Context> for GreetRef<'a> {
    fn greet(_context: &Context) {}
}

cgp_namespace! {
    new ShopNamespace {
        <'a> GreeterComponent: GreetRef<'a>,
    }
}

fn main() {}
