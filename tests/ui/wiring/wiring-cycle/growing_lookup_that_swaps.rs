//! A lookup that swaps the two parts of its type at every step, and grows in two branches.
//!
//! `ShowSwapped` provides `CanShow<Two<A, B>>` by requiring it of `Two<B, Vec<A>>` and of
//! `Two<B, Option<A>>`. A requirement therefore holds the one from two steps before, and not the
//! last one. The tool still stops after a few steps, and names the first larger requirement.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

pub struct Two<A, B>(pub A, pub B);

#[cgp_impl(new ShowSwapped)]
#[uses(CanShow<Two<B, Vec<A>>>, CanShow<Two<B, Option<A>>>)]
impl<A, B> Shower<Two<A, B>> {
    fn show(&self, _value: Two<A, B>) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowSwapped,
    }
}

check_components! {
    App {
        ShowerComponent: Two<u8, u16>,
    }
}

fn main() {}
