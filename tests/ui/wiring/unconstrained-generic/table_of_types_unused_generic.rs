//! An unused parameter on an entry of a namespace that has entries for types alone.
//!
//! The tool knows a namespace by an entry for a component or a path, so it takes `TableA` for an
//! ordinary trait, and rustc's `E0207` stays.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
