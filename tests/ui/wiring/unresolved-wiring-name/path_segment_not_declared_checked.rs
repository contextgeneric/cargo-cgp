//! A check of a component whose provider shows two types, beside a path with a type that nothing
//! declares.
//!
//! The output must show the error on `Missing` alone. The table has no entry for `u16`, so the
//! path on `Missing` can stand for it. Every provider is right, and a `[CGP-E020]` on the check
//! would be false.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020 CGP-E044

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowAny)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) {}
}

#[cgp_component(Starter)]
pub trait CanStart {
    fn start(&self);
}

#[cgp_impl(new StartByShow)]
#[uses(CanShow<u8>, CanShow<u16>)]
impl Starter {
    fn start(&self) {
        self.show(&1u8);
        self.show(&1u16);
    }
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        StarterComponent: StartByShow,
        @ShowerComponent.Missing: ShowAny,
        @ShowerComponent.u8: ShowAny,
    }
}

check_components! {
    App {
        StarterComponent,
    }
}

fn main() {}
