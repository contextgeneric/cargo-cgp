//! A wiring cycle beside a key that nothing declares, for another component.
//!
//! The output must show the error on `Missing`, and the `[CGP-E020]` on the call. The entry
//! `GreeterComponent: UseContext` loops whatever `Missing` is, so the `help` must name
//! `UseContext`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::core::component::UseContext;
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

delegate_components! {
    App {
        Missing: GreetHello,
        GreeterComponent: UseContext,
    }
}

fn main() {
    App.greet();
}
