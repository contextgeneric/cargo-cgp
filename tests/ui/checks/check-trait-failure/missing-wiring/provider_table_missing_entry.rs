//! Providers that ask for an entry of their own table by a bound, which the table lacks.
//!
//! `SignWith` has another entry, `SignShared` none at all, and `SignByPath` asks for a path. Each
//! one implements `Signer` too, so its lookup could be taken for the one that the compiler tries
//! when a provider's own impl does not match. But it asks for another key than `Signer`'s. The
//! cause names the missing entry and the provider that asks for it, `[CGP-E114]`, in a check and
//! under `#[check_providers]`. The call on `App` has the cause of its check, and is left out.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E002 CGP-E101 CGP-E102 CGP-E114

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Namer)]
pub trait HasSpokenName {
    fn spoken_name(&self) -> String;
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

/// Asks for the entry of a component, where its table has another one.
#[cgp_impl(new SignWith<Tone>)]
impl<Tone> Signer
where
    SignWith<Tone>: DelegateComponent<NamerComponent>,
{
    fn sign(&self) -> String {
        "yours".to_owned()
    }
}

pub struct SpareComponent;

delegate_components! {
    <Tone> SignWith<Tone> {
        SpareComponent: NameBob,
    }
}

/// Asks for the entry of a component, where its table is empty.
#[cgp_impl(new SignShared<Tone>)]
impl<Tone> Signer
where
    SignShared<Tone>: DelegateComponent<NamerComponent>,
{
    fn sign(&self) -> String {
        "ours".to_owned()
    }
}

/// Asks for the entry of a path.
#[cgp_impl(new SignByPath<Tone>)]
impl<Tone> Signer
where
    SignByPath<Tone>: DelegateComponent<Path!(@app.NamerComponent)>,
{
    fn sign(&self) -> String {
        "theirs".to_owned()
    }
}

pub struct Polite;

pub struct App;

pub struct Shop;

pub struct Office;

delegate_components! {
    App {
        SignerComponent: SignWith<Polite>,
    }
}

delegate_components! {
    Shop {
        SignerComponent: SignShared<Polite>,
    }
}

delegate_components! {
    Office {
        SignerComponent: SignByPath<Polite>,
    }
}

check_components! {
    App {
        SignerComponent,
    }
}

check_components! {
    #[check_providers(SignShared<Polite>)]
    Shop {
        SignerComponent,
    }
}

check_components! {
    Office {
        SignerComponent,
    }
}

pub fn sign_all() -> String {
    App.sign()
}

fn main() {}
