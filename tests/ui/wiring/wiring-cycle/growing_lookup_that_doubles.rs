//! A lookup whose type holds the one before it twice, so that the type doubles at every step.
//!
//! `ShowPair` provides `CanShow<T>` by requiring `CanShow<(T, T)>`. Written out, the type of the
//! thirtieth step would have a billion parts. The tool stops after a few steps, and names the first
//! larger requirement.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowPair)]
#[uses(CanShow<(T, T)>)]
impl<T> Shower<T> {
    fn show(&self, _value: T) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowPair,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
