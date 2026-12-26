//! Two entries of a `delegate_and_check_components!` table whose keys overlap.
//!
//! The table of `App` wires `KeyedComponent<I>` for every `I`, and then `KeyedComponent<u8>`. The
//! one of `Shop` wires them the other way round. The two wirings conflict, which is the
//! `[CGP-E010]` on each table. The checks of the two entries conflict as well, and say nothing new,
//! so the tool drops their errors.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010

use cgp::prelude::*;

#[cgp_component {
    name: KeyedComponent<I>,
    provider: Keyed,
}]
pub trait CanKey<I> {
    fn key(&self, value: I);
}

#[cgp_impl(new KeyAny: KeyedComponent<I>)]
impl<I> Keyed<I> {
    fn key(&self, _value: I) {}
}

pub struct App;

// MISTAKE: the first entry wires `KeyedComponent<u8>` too.
delegate_and_check_components! {
    App {
        #[check_params(u8)]
        <I> KeyedComponent<I>: KeyAny,
        #[check_params(u8)]
        KeyedComponent<u8>: KeyAny,
    }
}

pub struct Shop;

// MISTAKE: the second entry wires `KeyedComponent<u8>` too.
delegate_and_check_components! {
    Shop {
        #[check_params(u8)]
        KeyedComponent<u8>: KeyAny,
        #[check_params(u8)]
        <I> KeyedComponent<I>: KeyAny,
    }
}

fn main() {}
