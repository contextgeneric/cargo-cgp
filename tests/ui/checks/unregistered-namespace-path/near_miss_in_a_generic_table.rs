//! Contexts that miss `@app.GreeterComponent`, where an entry over a parameter wires the near miss
//! `@App.GreeterComponent`.
//!
//! The entry of `<T> Store<T>` covers `Store<u8>`, that of `<T> Nested<Vec<T>>` covers
//! `Nested<Vec<u8>>`, and that of `<'a> View<'a>` covers `View<'static>`. Each block must have the
//! `help` on the similar key. `<T> Nested<Vec<T>>` does not cover `Nested<u8>`, whose block must
//! have only the `help` to wire the key.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E103 CGP-E113

use std::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

pub struct Store<T>(pub PhantomData<T>);

pub struct Nested<T>(pub PhantomData<T>);

pub struct View<'a>(pub &'a str);

delegate_components! {
    <T> Store<T> {
        namespace DefaultNamespace;

        @App.GreeterComponent: GreetHello,
    }
}

delegate_components! {
    <T> Nested<Vec<T>> {
        namespace DefaultNamespace;

        @App.GreeterComponent: GreetHello,
    }
}

delegate_components! {
    Nested<u8> {
        namespace DefaultNamespace;
    }
}

delegate_components! {
    <'a> View<'a> {
        namespace DefaultNamespace;

        @App.GreeterComponent: GreetHello,
    }
}

check_components! {
    #[check_trait(CheckStore)]
    Store<u8> {
        GreeterComponent,
    }

    #[check_trait(CheckNested)]
    Nested<Vec<u8>> {
        GreeterComponent,
    }

    #[check_trait(CheckOtherNested)]
    Nested<u8> {
        GreeterComponent,
    }

    #[check_trait(CheckView)]
    View<'static> {
        GreeterComponent,
    }
}

fn main() {}
