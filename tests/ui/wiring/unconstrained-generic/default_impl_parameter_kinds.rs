//! A `#[default_impl]` of a provider struct with several parameters, by their kind and by the key.
//!
//! The registration can use none of them, so the program has to choose one value for each. The tool
//! asks for the impl without the parameter instead, which cannot be written while the provider
//! names it.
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

pub struct ShowMix<'a, const N: usize>(pub PhantomData<&'a ()>);

// MISTAKE: the registration for `String` uses neither `'a` nor `N`.
#[cgp_impl(ShowMix<'a, N>)]
#[default_impl(String in DefaultImpls1<ShowImplComponent>)]
impl<'a, const N: usize> ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        format!("{value:N$}")
    }
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

cgp_namespace! {
    new AppNamespace
}

pub struct GreetTimes<const N: usize>;

// MISTAKE: the registration for `GreeterComponent` does not use `N`.
#[cgp_impl(GreetTimes<N>)]
#[default_impl(GreeterComponent in AppNamespace)]
impl<const N: usize> Greeter {
    fn greet(&self) -> String {
        "hi".repeat(N)
    }
}

fn main() {}
