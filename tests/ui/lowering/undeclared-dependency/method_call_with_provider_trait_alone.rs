//! A component's method called where only its provider trait is in scope, on a provider and on a
//! context.
//!
//! rustc takes the provider's function for a candidate, and suggests to call it without the value.
//! `AddOne::add_to(app, 1)` compiles, since `AddOne` is a provider and the call gives the context,
//! so that suggestion stays. `App::add_to(1)` would leave the context out, so the tool drops it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Adder)]
    pub trait CanAdd {
        fn add_to(&self, more: u32) -> u32;
    }

    #[cgp_impl(new AddOne)]
    impl Adder {
        fn add_to(&self, more: u32) -> u32 {
            more + 1
        }
    }

    pub struct App;
}

pub mod calls {
    use super::parts::{AddOne, Adder, App};

    pub fn of_provider(app: &App) -> u32 {
        AddOne.add_to(app, 1)
    }

    pub fn of_context(app: &App) -> u32 {
        app.add_to(1)
    }
}

#[cgp_fn]
pub fn describe(&self) -> u32 {
    1
}

fn main() {}
