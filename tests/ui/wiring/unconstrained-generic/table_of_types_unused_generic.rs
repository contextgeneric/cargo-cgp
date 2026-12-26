//! An unused parameter on an entry of a namespace that has entries for types alone.
//!
//! The tool knows `TableA` as a namespace by the macro that wrote it, and the `[CGP-E019]` names
//! the entry in it.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowText)]
impl ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

pub struct ShowWith<T>(pub T);

// MISTAKE: the key `String` does not use `T`.
cgp_namespace! {
    new TableA {
        <T> String: ShowWith<T>,
    }
}

fn main() {}
