//! `Pair<u8, u16>` misses `@app.GreeterComponent`, and only the entry of `<T> Pair<T, T>` wires the
//! near miss `@App.GreeterComponent`.
//!
//! That entry covers no pair of two different types. The tool compares each argument of the two
//! types alone, so it counts the entry, and the first `help` says that a similar key exists in the
//! wiring of `Pair<u8, u16>`, which is wrong.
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

pub struct Pair<A, B>(pub PhantomData<(A, B)>);

delegate_components! {
    <T> Pair<T, T> {
        namespace DefaultNamespace;

        @App.GreeterComponent: GreetHello,
    }
}

delegate_components! {
    Pair<u8, u16> {
        namespace DefaultNamespace;
    }
}

check_components! {
    Pair<u8, u16> {
        GreeterComponent,
    }
}

fn main() {}
