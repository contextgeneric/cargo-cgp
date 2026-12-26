//! A lookup that grows in two branches of one provider.
//!
//! `ShowNested` provides `CanShow<T>` by requiring both `CanShow<Vec<T>>` and `CanShow<Option<T>>`,
//! so the requirements double at every step. The tool stops after a few steps, and names the first
//! larger requirement and the provider that has it.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>, CanShow<Option<T>>)]
impl<T> Shower<T> {
    fn show(&self, _value: T) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowNested,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
