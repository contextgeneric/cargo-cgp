//! A component wired to `UseContext`, reached by a method call on a pointer to the context.
//!
//! The output must show a `[CGP-E020]` on the call, with a `help` that names `UseContext` and
//! `App`. `Shared` is a pointer that the program defines. It has no wiring, and the call reaches
//! `App` through its `Deref`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use core::ops::Deref;

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: UseContext,
    }
}

pub struct Shared(pub App);

impl Deref for Shared {
    type Target = App;

    fn deref(&self) -> &App {
        &self.0
    }
}

fn main() {
    Shared(App).show(&1u8);
}
