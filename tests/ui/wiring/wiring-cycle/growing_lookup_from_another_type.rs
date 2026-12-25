//! A check of a consumer trait for a type whose own provider is sound, but requires the trait for a
//! type whose lookup grows.
//!
//! `ShowPair` provides `CanShow<Pair>` by requiring `CanShow<Vec<u8>>`, which `ShowNested` provides
//! by requiring `CanShow<Vec<Vec<u8>>>`, and so on. The tool names `CanShow<Vec<u8>>` as the first
//! larger requirement, and its help says to replace `ShowPair`. The provider whose requirement
//! grows is `ShowNested`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

pub struct Pair;

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<Vec<T>>>)]
impl<T> Shower<Vec<T>> {
    fn show(&self, value: Vec<T>) {
        self.show(vec![value]);
    }
}

#[cgp_impl(new ShowPair)]
#[uses(CanShow<Vec<u8>>)]
impl Shower<Pair> {
    fn show(&self, _value: Pair) {
        self.show(vec![1u8]);
    }
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.Pair: ShowPair,
        @ShowerComponent.<T> Vec<T>: ShowNested,
    }
}

check_components! {
    App {
        ShowerComponent: Pair,
    }
}

fn main() {}
