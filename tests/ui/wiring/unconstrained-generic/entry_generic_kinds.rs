//! Entries that bind a parameter their key does not use, by the kind of the parameter and of the
//! key.
//!
//! `App`'s parameter is a const, `Shop`'s key is a type, and in `Kiosk` and `Table` the parameter
//! is the provider itself. Each entry becomes one `[CGP-E019]`. A parameter alone is no provider
//! that a reader wrote, so the last two helps point at where the entry uses it.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct GreetWith<T>(pub PhantomData<T>);

#[cgp_provider]
impl<Context, T> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) -> String {
        "hi".to_owned()
    }
}

pub struct GreetTimes<const N: usize>;

#[cgp_provider]
impl<Context, const N: usize> Greeter<Context> for GreetTimes<N> {
    fn greet(_context: &Context) -> String {
        "hi".repeat(N)
    }
}

pub struct App;

// MISTAKE: the key does not use `N`.
delegate_components! {
    App {
        <const N: usize> GreeterComponent: GreetTimes<N>,
    }
}

pub struct Shop;

// MISTAKE: the key does not use `T`.
delegate_components! {
    Shop {
        <T> String: GreetWith<T>,
    }
}

pub struct Kiosk;

// MISTAKE: the key does not use `Provider`.
delegate_components! {
    Kiosk {
        <Provider> GreeterComponent: Provider,
    }
}

// MISTAKE: the key does not use `Provider`.
cgp_namespace! {
    new Table {
        <Provider> GreeterComponent: Provider,
    }
}

fn main() {}
