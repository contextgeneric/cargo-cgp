//! Entries whose value uses a lifetime that their key does not, beside other parameters.
//!
//! rustc accepts a lifetime that nothing uses, as in `Kiosk`, and rejects one that the entry's
//! value names. The `[CGP-E019]` lists such a lifetime with the types and constants, and its help
//! asks for what each can be replaced by. The compiler prints a reference without its lifetime, so
//! for `Mall` and `Park` the help points at where the entry uses it and does not quote the
//! provider.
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
