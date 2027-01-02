//! Keys that are generic types and conflict in other ways than one covering the other.
//!
//! `App` wires `Wrap<T>` twice. In `Shop`, the two keys meet at `Pair<u8, u8>`, which neither
//! writes. In `Mall`, one entry redirects the key that another wires. In `Kiosk`, the parameter is
//! a lifetime, which the compiler leaves out of a reference, so the two keys read alike. In
//! `Depot`, the keys meet at a type whose parts stay open, and the part that the first key leaves
//! open reads as `_`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010 CGP-E011 CGP-E013

use cgp::prelude::*;

pub struct Wrap<T>(pub T);

pub struct Pair<A, B>(pub A, pub B);

pub struct First;

pub struct Second;

pub struct App;

// MISTAKE: the key has two entries.
delegate_components! {
    App {
        <T> Wrap<T>: First,
        <T> Wrap<T>: Second,
    }
}

pub struct Shop;

// MISTAKE: both entries wire `Pair<u8, u8>`.
delegate_components! {
    Shop {
        <T> Pair<T, u8>: First,
        <T> Pair<u8, T>: Second,
    }
}

pub struct Mall;

// MISTAKE: the key has a redirect and a provider.
delegate_components! {
    Mall {
        <T> Wrap<T> => @app.wraps,
        <T> Wrap<T>: Second,
    }
}

pub struct Kiosk;

// MISTAKE: the first entry covers the second one.
delegate_components! {
    Kiosk {
        <'a> &'a str: First,
        &'static str: Second,
    }
}

pub struct Depot;

// MISTAKE: both entries wire a `Pair` of two `Wrap`s.
delegate_components! {
    Depot {
        <T, U> Pair<T, Wrap<U>>: First,
        <T, U> Pair<Wrap<T>, U>: Second,
    }
}

fn main() {}
