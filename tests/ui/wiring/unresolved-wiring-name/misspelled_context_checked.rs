//! A wiring table for a context whose name is misspelled, which also checks its entries.
//!
//! The table names `Ap`, which nothing declares, in place of `App`. The tool takes the name for a
//! provider in the header of a `#[cgp_impl]`, and its `help` declares a provider of that name.
//! rustc reports the name a second time, for the check of the entry.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: usability
//@codes: CGP-E038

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
