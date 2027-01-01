//! A component that is wired twice, to a provider that nothing declares and to `UseContext`.
//!
//! The output must show the error on `Missing`, the conflict of the two entries, and a
//! `[CGP-E020]` on the call. The entry `GreeterComponent: UseContext` loops whatever `Missing`
//! is. The compiler chooses neither entry, so the `[CGP-E020]` names no provider.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: CGP-E010 CGP-E043

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: Missing,
    }
}

delegate_components! {
    App {
        GreeterComponent: UseContext,
    }
}

fn main() {
    App.greet();
}
