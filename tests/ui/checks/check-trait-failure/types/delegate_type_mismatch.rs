//! A provider that pins what a table maps a key to, where the table maps it to another provider.
//!
//! `GreetPolitely` requires that `App` wire `NamerComponent` to `NameAda`, and `App` wires it to
//! `NameBob`. The tool names both providers. `SignWith` requires the same of its own table, which
//! holds `NameBob` too. The tool leaves that error to rustc, because it takes a lookup below a
//! provider that has an impl of its own for a dead end.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Namer)]
pub trait HasSpokenName {
    fn spoken_name(&self) -> String;
}

#[cgp_impl(new NameAda)]
impl Namer {
    fn spoken_name(&self) -> String {
        "Ada".to_owned()
    }
}

#[cgp_impl(new NameBob)]
impl Namer {
    fn spoken_name(&self) -> String {
        "Bob".to_owned()
    }
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetPolitely)]
impl Greeter
where
    Self: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn greet(&self) -> String {
        "good day".to_owned()
    }
}

#[cgp_component(Signer)]
pub trait CanSign {
    fn sign(&self) -> String;
}

#[cgp_impl(new SignWith<Tone>)]
impl<Tone> Signer
where
    SignWith<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn sign(&self) -> String {
        "yours".to_owned()
    }
}

delegate_components! {
    <Tone> SignWith<Tone> {
        NamerComponent: NameBob,
    }
}

pub struct Polite;

pub struct App;

delegate_components! {
    App {
        NamerComponent: NameBob,
        GreeterComponent: GreetPolitely,
        SignerComponent: SignWith<Polite>,
    }
}

check_components! {
    App {
        GreeterComponent,
        SignerComponent,
    }
}

fn main() {}
