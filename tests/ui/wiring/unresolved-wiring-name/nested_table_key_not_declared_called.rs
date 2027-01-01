//! A call through a nested `UseDelegate` table that has a key which nothing declares.
//!
//! The output must show the error on `Missing` alone. The nested table has no entry for `u16`, so
//! the key `Missing` can stand for it. Every provider is right, and a `[CGP-E020]` on the call
//! would be false.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::prelude::*;

#[cgp_component(Shower)]
#[derive_delegate(UseDelegate<T>)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowAny)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) {}
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByShow)]
#[uses(CanShow<u8>, CanShow<u16>)]
impl Greeter {
    fn greet(&self) {
        self.show(&1u8);
        self.show(&1u16);
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: UseDelegate<new ShowerTable {
            u8: ShowAny,
            Missing: ShowAny,
        }>,
        GreeterComponent: GreetByShow,
    }
}

fn main() {
    App.greet();
}
