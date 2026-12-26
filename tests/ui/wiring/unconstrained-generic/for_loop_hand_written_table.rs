//! A `for` loop over a trait that the program wrote by hand in the form of a namespace.
//!
//! `TableA` comes from no macro, and has an entry for a type alone, so nothing tells it from an
//! ordinary trait with a type `Delegate`. The tool therefore reports the mistake as the
//! `[CGP-E019]` of an entry, whose help says to remove the loop's variables. The fix is to write
//! `T` in the key.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

pub trait TableA<Table> {
    type Delegate;
}

impl<Table> TableA<Table> for String {
    type Delegate = ShowText;
}

pub struct App;

// MISTAKE: the key does not use `T`.
delegate_components! {
    App {
        for <T, Provider> in TableA {
            @app.ShowImplComponent: Provider,
        }
    }
}

fn main() {}
