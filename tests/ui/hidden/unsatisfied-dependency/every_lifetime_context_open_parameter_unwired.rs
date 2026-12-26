//! A call that leaves a component's parameter open, on an unwired context over every lifetime.
//!
//! `need` requires `for<'a> View<'a>: CanShow<T>`, and nothing settles the `T` of its argument.
//! `View` wires no `ShowerComponent`. The tool says that `View` is not a provider of `Shower`. For
//! a component without a parameter, it names the entry that is missing.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

pub struct View<'a>(pub &'a str);

pub fn need<T>(_value: T)
where
    for<'a> View<'a>: CanShow<T>,
{
}

pub fn run() {
    need(Default::default());
}

fn main() {}
