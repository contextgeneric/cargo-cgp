//! A provider that requires an associated type over every lifetime, where it is another type.
//!
//! `GreetParts` requires `for<'a> Self: HasPart<&'a str, Part = u8>`, and `Part` is `u16` for every
//! `&'a str`. The tool panics on the lifetime, so rustc's error stays, with a note that asks to
//! report a bug. For a requirement without such a lifetime, it names both types.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
