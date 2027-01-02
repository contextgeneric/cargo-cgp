//! A call that leaves the type open, on a context over every lifetime with an empty `open`.
//!
//! `need` requires `for<'a> View<'a>: CanShow<T>`, and nothing settles the `T` of its argument.
//! `View` opens `ShowerComponent` and has no entry under it. The tool says that `View` has no
//! entry under `@ShowerComponent`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E103 CGP-E113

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
    need(Default::default());
}

fn main() {}
