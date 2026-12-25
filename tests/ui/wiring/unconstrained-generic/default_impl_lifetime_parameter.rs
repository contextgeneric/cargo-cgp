//! A lifetime that only the provider names, in a `#[default_impl]` and in a `cgp_namespace!` entry.
//!
//! `ShowRef<'a>` names the lifetime, and the tool counts type parameters alone as used by the
//! provider. So the `[CGP-E018]` asks for `ShowRef<'a>`'s impl without `'a`, and does not say to
//! write one lifetime in its place, such as `ShowRef<'static>`, which is the fix. The entry of
//! `ShopNamespace` gets the same message, although it registers no `#[default_impl]`. In a
//! context's wiring such an entry keeps rustc's error, as `entry_lifetime_not_in_key` shows.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E018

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
