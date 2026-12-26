//! A provider that pins an entry of its own table, reached in other ways than a plain check.
//!
//! `SignWith` requires that its own table map `NamerComponent` to `NameAda`, and the table maps it
//! to `NameBob`. `Letter` uses the provider as an inner one, `Memo` checks it through
//! `#[check_providers]`, and `Note` is called without a check. `SignShared` requires the same, and
//! its table takes `NameBob` from a namespace. The output names both providers for each.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E005 CGP-E101 CGP-E102 CGP-E116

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

cgp_namespace! {
    new SharedNames {
        NamerComponent: NameBob,
    }
}

#[cgp_impl(new SignShared<Tone>)]
impl<Tone> Signer
where
    SignShared<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn sign(&self) -> String {
        "ours".to_owned()
    }
}

delegate_components! {
    <Tone> SignShared<Tone> {
        namespace SharedNames;
    }
}

#[cgp_impl(new SignTwice<Inner>)]
#[use_provider(Inner: Signer)]
impl<Inner> Signer {
    fn sign(&self) -> String {
        Inner::sign(self) + &Inner::sign(self)
    }
}

pub struct Polite;

pub struct Letter;

pub struct Memo;

pub struct Note;

pub struct Card;

delegate_components! {
    Letter {
        SignerComponent: SignTwice<SignWith<Polite>>,
    }
}

delegate_components! {
    Memo {
        SignerComponent: SignWith<Polite>,
    }
}

delegate_components! {
    Note {
        SignerComponent: SignWith<Polite>,
    }
}

delegate_components! {
    Card {
        SignerComponent: SignShared<Polite>,
    }
}

check_components! {
    Letter {
        SignerComponent,
    }
}

check_components! {
    #[check_providers(SignWith<Polite>)]
    Memo {
        SignerComponent,
    }
}

check_components! {
    Card {
        SignerComponent,
    }
}

fn main() {
    Note.sign();
}
