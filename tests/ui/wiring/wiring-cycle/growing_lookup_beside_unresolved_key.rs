//! A lookup that grows at each step, beside a key that nothing declares.
//!
//! The output must show the error on `Missing`, and a `[CGP-E021]` on the call. `ShowNested`
//! requires `CanShow<Vec<T>>` to show `T`, whatever `Missing` is. The lookup does not lead back
//! to itself, so a `[CGP-E020]` would be false.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowNested,
        Missing: ShowNested,
    }
}

fn main() {
    App.show(&1u8);
}
