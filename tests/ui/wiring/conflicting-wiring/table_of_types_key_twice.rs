//! A key wired twice in a namespace that has entries for types alone.
//!
//! The tool knows a namespace by an entry for a component or a path, so it takes `TableA` for an
//! ordinary trait, and rustc's `E0119` stays.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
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

#[cgp_impl(new ShowUpper)]
impl ShowImpl<String> {
    fn show(&self, value: &String) -> String {
        value.to_uppercase()
    }
}

// MISTAKE: `String` has two entries.
cgp_namespace! {
    new TableA {
        String: ShowText,
        String: ShowUpper,
    }
}

fn main() {}
