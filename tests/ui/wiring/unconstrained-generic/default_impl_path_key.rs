//! A `#[default_impl]` at a path key on a provider impl that is generic over `T`.
//!
//! The provider struct does not use the parameter, so the `[CGP-E018]` can word the fix for a path
//! as for a type: write the impl for that key alone.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E018

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_component(ShowImpl)]
#[prefix(@app in AppNamespace)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

cgp_namespace! {
    new AppNamespace
}

#[cgp_impl(new ShowWithDisplay)]
#[default_impl(@app.ShowImplComponent in AppNamespace)]
impl<T: Display> ShowImpl<T> {
    fn show(&self, value: &T) -> String {
        format!("{value}")
    }
}

fn main() {}
