//! A `for` loop over a namespace with no entry for a component or a path, whose key skips the
//! loop's variable.
//!
//! `TableA` has an entry for a type alone. The tool knows it as a namespace by the `cgp_namespace!`
//! that wrote it, so the loop gets its `[CGP-E017]`.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017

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

cgp_namespace! {
    new TableA {
        String: ShowText,
    }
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
