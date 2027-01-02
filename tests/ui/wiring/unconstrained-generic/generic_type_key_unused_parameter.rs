//! Entries and a registration for a key that is a generic type, which leaves another parameter out.
//!
//! The key `Wrap<T>` uses `T` and not `U`. Each entry gets its `[CGP-E019]` and the registration
//! its `[CGP-E018]`, which name the key with its parameter.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E018 CGP-E019

use std::fmt::Display;

use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

pub struct ShowWith<U>(pub U);

pub struct Wrap<T>(pub T);

pub struct App;

// MISTAKE: the key does not use `U`.
delegate_components! {
    App {
        <T, U> Wrap<T>: ShowWith<U>,
    }
}

// MISTAKE: the key does not use `U`.
cgp_namespace! {
    new AppNamespace {
        <T, U> Wrap<T>: ShowWith<U>,
    }
}

cgp_namespace! {
    new Defaults {}
}

// MISTAKE: the provider's impl is generic over `U`.
#[cgp_impl(new ShowText)]
#[default_impl(Wrap<T> in Defaults)]
impl<T: Display, U: From<T>> ShowImpl<(T, U)> {
    fn show(&self, value: &(T, U)) -> String {
        value.0.to_string()
    }
}

fn main() {}
