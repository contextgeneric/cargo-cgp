//! A lookup that grows without an end, where each larger type also lacks a trait of its own.
//!
//! `ShowNested` shows a `T` by showing a `Vec<T>`, and asks for `T: IsNamed`. Every larger type
//! lacks that trait too. The tool reports the bound for `u8` alone, and a note says that the lookup
//! grows as well.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

pub trait IsNamed {}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>)]
impl<T> Shower<T>
where
    T: IsNamed,
{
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
