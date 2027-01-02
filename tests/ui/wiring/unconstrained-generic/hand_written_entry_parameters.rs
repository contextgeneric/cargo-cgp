//! Wiring entries written by hand as impls, whose bounds bind some of their parameters.
//!
//! A parameter on the right of an associated-type bound is bound once the bound's own types are. In
//! `Kiosk<T>`, `T` binds `I`, and `I` then binds `J`, whichever bound comes first, so the
//! `[CGP-E019]` names `U` alone. In `Shop`, nothing binds `T`, so `I` is not bound either, and both
//! are named. The entries of `Mall` and `Registry` have a parameter as their key, which has no
//! wording, so their errors stay as rustc wrote them.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

use core::fmt::Display;

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

pub struct First;

pub struct Pair<A, B>(pub A, pub B);

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new TableA {
        String: First,
        GreeterComponent: GreetHello,
    }
}

pub struct Kiosk<T>(pub T);

// MISTAKE: nothing binds `U`.
impl<T, I, J, U> DelegateComponent<GreeterComponent> for Kiosk<T>
where
    I: Iterator<Item = J>,
    T: Iterator<Item = I>,
{
    type Delegate = Pair<J, U>;
}

pub struct Shop;

// MISTAKE: nothing binds `T`.
impl<I, T> DelegateComponent<GreeterComponent> for Shop
where
    T: Iterator<Item = I>,
{
    type Delegate = Pair<I, I>;
}

pub struct Mall;

// MISTAKE: the key does not use the variable `T` of the table's bound.
impl<Key: Display, T, Provider> DelegateComponent<Key> for Mall
where
    T: TableA<Mall, Delegate = Provider>,
{
    type Delegate = Provider;
}

cgp_namespace! {
    new Registry {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: nothing uses `U`.
impl<Key: Display, U, Components> Registry<Components> for Key {
    type Delegate = First;
}

fn main() {}
