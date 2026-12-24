//! A `#[default_impl]` of a provider struct that is generic over a const parameter.
//!
//! `ShowPadded<N>` names the parameter, and the tool counts type parameters alone as used by the
//! provider. So the `[CGP-E018]` asks for `ShowPadded<N>`'s impl without `N`, which cannot be
//! written, where the fix is to register one value, such as `ShowPadded<8>`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
