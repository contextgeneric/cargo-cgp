//! A call on a context over every lifetime, whose `open` statement has no entry for the type.
//!
//! `need(1_u8)` requires `for<'a> View<'a>: CanShow<u8>`. `View` opens `ShowerComponent` and has no
//! entry for `u8`. The tool names the entry, and calls `View` a provider. For a context without
//! such a lifetime, it says that the wiring of the context lacks the entry.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E114

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

pub struct View<'a>(pub &'a str);

delegate_components! {
    <'a> View<'a> {
        open ShowerComponent;
    }
}

pub fn need<T>(_value: T)
where
    for<'a> View<'a>: CanShow<T>,
{
}

pub fn run() {
    need(1_u8);
}

fn main() {}
