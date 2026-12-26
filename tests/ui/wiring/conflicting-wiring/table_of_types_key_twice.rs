//! A key wired twice in a namespace that has entries for types alone.
//!
//! The tool knows `TableA` as a namespace by the macro that wrote it, and the `[CGP-E010]` names
//! the key.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010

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
