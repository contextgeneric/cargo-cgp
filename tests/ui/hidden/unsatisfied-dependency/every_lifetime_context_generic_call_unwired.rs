//! A call of a generic function that needs a context over every lifetime, without its wiring.
//!
//! `need<T>` requires `for<'a> View<'a>: CanGreet`, and `View` wires no `GreeterComponent`. The
//! component does not take the type of the argument. The tool names the entry that is missing.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct View<'a>(pub &'a str);

pub fn need<T>(_value: T)
where
    for<'a> View<'a>: CanGreet,
{
}

pub fn run() {
    need(1_u8);
}

fn main() {}
