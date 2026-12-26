//! A lookup that grows behind another type, where one provider serves both types.
//!
//! `ShowAll` provides `CanShow<Pair>` by requiring `CanShow<Vec<u8>>`, and `CanShow<Vec<T>>` by
//! requiring `CanShow<Vec<Vec<T>>>`. The tool knows the steps of the loop by their provider, so it
//! counts the step from `Pair` as the first one. Its help says to replace `ShowAll`, which is
//! right, by the requirement of the impl for `Pair`. The impl whose requirement grows is the one
//! for `Vec<T>`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

pub struct Pair;

pub struct ShowAll;

#[cgp_impl(ShowAll)]
#[uses(CanShow<Vec<u8>>)]
impl Shower<Pair> {
    fn show(&self, _value: Pair) {
        self.show(vec![1u8]);
    }
}

#[cgp_impl(ShowAll)]
#[uses(CanShow<Vec<Vec<T>>>)]
impl<T> Shower<Vec<T>> {
    fn show(&self, value: Vec<T>) {
        self.show(vec![value]);
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowAll,
    }
}

check_components! {
    App {
        ShowerComponent: Pair,
    }
}

fn main() {}
