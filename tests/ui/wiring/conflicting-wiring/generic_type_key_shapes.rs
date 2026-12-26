//! Keys that are generic types and conflict in other ways than one covering the other.
//!
//! `App` wires `Wrap<T>` twice. In `Shop`, the two keys meet at `Pair<u8, u8>`, which neither
//! writes. In `Mall`, one entry redirects the key that another wires. In `Kiosk`, the parameter is
//! a lifetime. A key with a parameter has no wording outside a path, so rustc's `E0119`s stay.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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

fn main() {}
