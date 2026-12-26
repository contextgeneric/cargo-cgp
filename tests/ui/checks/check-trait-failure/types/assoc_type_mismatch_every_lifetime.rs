//! A provider that requires an associated type over every lifetime, where it is another type.
//!
//! `GreetParts` requires `for<'a> Self: HasPart<&'a str, Part = u8>`, and `Part` is `u16` for every
//! `&'a str`. The tool names both types, as for a requirement without such a lifetime.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::prelude::*;

pub trait HasPart<K> {
    type Part;
}

impl<'a, T> HasPart<&'a str> for T {
    type Part = u16;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetParts)]
impl Greeter
where
    Self: for<'a> HasPart<&'a str, Part = u8>,
{
    fn greet(&self) {}
}

pub struct App;

delegate_components! { App { GreeterComponent: GreetParts } }

check_components! { App { GreeterComponent } }

fn main() {}
