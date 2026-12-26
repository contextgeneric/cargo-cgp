//! A lookup that grows without an end, where each larger type also lacks a trait of its own.
//!
//! `ShowNested` shows a `T` by showing a `Vec<T>`, and asks for `T: IsNamed`. The tool lists that
//! bound for `u8` and for each larger type up to the depth of its search, and does not say that the
//! lookup grows. The first bound alone says what is missing.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
