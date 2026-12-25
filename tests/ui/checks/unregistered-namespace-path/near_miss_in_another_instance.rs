//! `Store<u8>` misses `@app.GreeterComponent`, and only `Store<u16>` wires the near miss
//! `@App.GreeterComponent`.
//!
//! The block is `[CGP-E113]` on `Store<u8>`. Its first `help` says that a similar key exists in the
//! wiring of `Store<u8>`, which is wrong: a near miss is looked for in every table of the struct
//! `Store`, whatever its arguments.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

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

delegate_components! {
    Store<u8> {
        namespace DefaultNamespace;
    }
}

delegate_components! {
    Store<u16> {
        namespace DefaultNamespace;

        @App.GreeterComponent: GreetHello,
    }
}

check_components! {
    Store<u8> {
        GreeterComponent,
    }
}

fn main() {}
