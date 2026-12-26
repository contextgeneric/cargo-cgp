//! Entries whose value uses a lifetime that their key does not, beside other parameters.
//!
//! rustc accepts a lifetime that nothing uses, as in `Kiosk`, and rejects one that the entry's
//! value names. The tool leaves these errors, whose suggestion adds the lifetime to the context.
//! For `Shop` it reports the type and the constant alone, and asks for concrete types in place of
//! both.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E019

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetWith<T>(pub PhantomData<T>);

#[cgp_provider]
impl<T, Context> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) {}
}

pub struct GreetMix<'a, T, const N: usize>(pub PhantomData<(&'a (), T)>);

#[cgp_provider]
impl<'a, T, const N: usize, Context> Greeter<Context> for GreetMix<'a, T, N> {
    fn greet(_context: &Context) {}
}

pub struct Shop;

// MISTAKE: the key uses none of the three parameters.
delegate_components! {
    Shop {
        <'a, T, const N: usize> GreeterComponent: GreetMix<'a, T, N>,
    }
}

pub struct Named<'b>(pub &'b str);

// MISTAKE: the key does not use `'a`. The context binds `'b`.
delegate_components! {
    <'b> Named<'b> {
        <'a> GreeterComponent: GreetMix<'a, &'b str, 2>,
    }
}

pub struct Mall;

// MISTAKE: the key uses neither lifetime.
delegate_components! {
    Mall {
        <'a, 'b> GreeterComponent: GreetWith<(&'a u8, &'b u8)>,
    }
}

pub struct Park;

// MISTAKE: the key does not use `'a`. The bound lifetime `'x` is no parameter.
delegate_and_check_components! {
    Park {
        <'a> GreeterComponent: GreetWith<for<'x> fn(&'x u8) -> PhantomData<&'a u8>>,
    }
}

pub struct Kiosk;

// MISTAKE: the key does not use `T`. The unused `'a` is no error of rustc's.
delegate_components! {
    Kiosk {
        <'a, T> GreeterComponent: GreetWith<T>,
    }
}

fn main() {}
