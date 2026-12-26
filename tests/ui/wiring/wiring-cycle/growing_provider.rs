//! A higher-order provider that requires a larger one of its own kind.
//!
//! `Repeat<Inner>` provides `CanGreet` by requiring that `Repeat<Repeat<Inner>>` provides it, so
//! the provider grows at every step, and no argument of the trait does. The tool names
//! `Repeat<()>`, the provider that the context wires, as the larger type, and its help names no
//! provider.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new Repeat<Inner>)]
#[use_provider(Repeat<Repeat<Inner>>: Greeter)]
impl<Inner> Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: Repeat<()>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
