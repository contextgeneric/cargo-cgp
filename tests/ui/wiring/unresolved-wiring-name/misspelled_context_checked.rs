//! A wiring table for a context whose name is misspelled, which also checks its entries.
//!
//! The table names `Ap`, which nothing declares, in place of `App`. The tool leaves rustc's error,
//! which suggests `App`. rustc reports the name a second time at the key, for the check of the
//! entry. The edit that it suggests there would replace the key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_and_check_components! {
    Ap {
        GreeterComponent: GreetHello,
    }
}

fn main() {}
