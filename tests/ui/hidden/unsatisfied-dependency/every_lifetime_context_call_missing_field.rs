//! A call that needs a context over every lifetime, where that context lacks a field.
//!
//! `need` requires `for<'a> View<'a>: CanGreet`, and the provider that `View` wires reads a field
//! `count`, which `View` does not have. The tool names the missing field. Its chain also shows the
//! step from `View` to its own wiring, which it leaves out for a context without such a lifetime.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetCount)]
impl Greeter {
    fn greet(&self, #[implicit] count: &u32) {
        let _ = count;
    }
}

#[derive(HasField)]
pub struct View<'a> {
    pub text: &'a str,
}

delegate_components! { <'a> View<'a> { GreeterComponent: GreetCount } }

pub fn need<T>(_value: T)
where
    for<'a> View<'a>: CanGreet,
{
}

pub fn run() {
    need(1_u8);
}

fn main() {}
