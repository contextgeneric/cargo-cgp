//! A `for` loop over a namespace with no entry for a component or a path, whose key skips the
//! loop's variable.
//!
//! The tool knows a program's namespace by such an entry, and `TableA` has one for a type alone. So
//! it does not take the loop for one, and reports the mistake as the `[CGP-E019]` of an entry,
//! whose help says to remove the loop's variables. The fix is to write `T` in the key, as the
//! `[CGP-E017]` of `for_loop_key_without_var` says.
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
