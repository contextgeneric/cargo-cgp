//! A `#[default_impl]` of a provider struct that is generic over a const parameter.
//!
//! `ShowPadded<N>` names the parameter, and the registration for `String` cannot. The program has
//! to register one value, such as `ShowPadded<8>`, so the help of the `[CGP-E018]` asks for one
//! value in place of `N`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E018

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(ShowImpl)]
#[prefix(@app in AppNamespace)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

cgp_namespace! {
    new AppNamespace
}

pub struct ShowPadded<const N: usize>;

#[cgp_impl(ShowPadded<N>)]
#[default_impl(String in DefaultImpls1<ShowImplComponent>)]
impl<const N: usize> ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        format!("{value:N$}")
    }
}

fn main() {}
