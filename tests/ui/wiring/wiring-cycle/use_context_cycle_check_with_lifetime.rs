//! A component wired to `UseContext` on a context with a lifetime, reached by a check.
//!
//! The output must show a `[CGP-E020]` on the entry, with a `help` that names `UseContext`. The
//! lifetime does not choose the wiring, so the tool can read the entry, which it cannot for the
//! type parameter of `generic_check_cycle`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct View<'a>(pub &'a str);

delegate_components! {
    <'a> View<'a> {
        GreeterComponent: UseContext,
    }
}

check_components! {
    <'a> View<'a> {
        GreeterComponent,
    }
}

fn main() {}
