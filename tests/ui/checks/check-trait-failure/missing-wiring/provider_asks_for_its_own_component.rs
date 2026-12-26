//! A provider that asks for the entry of its own component in its own table, which lacks it.
//!
//! `GreetTwice` implements `Greeter`, and its bound looks `GreeterComponent` up in its own table.
//! The compiler makes the same lookup when a provider's own impl does not match, so the tool takes
//! this one for such a wrong turn and names no cause. The compiler's error stays, whose notes name
//! the bound.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetTwice<Tone>)]
impl<Tone> Greeter
where
    GreetTwice<Tone>: DelegateComponent<GreeterComponent>,
{
    fn greet(&self) {}
}

pub struct Polite;

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetTwice<Polite>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
