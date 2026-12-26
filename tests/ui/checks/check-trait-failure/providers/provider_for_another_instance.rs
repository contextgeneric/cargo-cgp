//! A generic provider and a generic table, each wired as another instance than the one that has the
//! impl or the entry.
//!
//! `App` wires `Say<u8>`, and only `Say<u16>` implements `Greeter`. The tool looks for an argument
//! of `Greeter` that the impl does not take, and the difference is in the provider itself, so it
//! names no cause. The compiler's notes name both instances. `Shop` wires the table `Names<u8>`,
//! and only `Names<u16>` has an entry. That one gets its `[CGP-E114]`, which names the instance
//! that lacks the entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E002 CGP-E101 CGP-E102 CGP-E114

use std::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Say<T>(pub PhantomData<T>);

#[cgp_impl(Say<u16>)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Names<T>(pub PhantomData<T>);

delegate_components! {
    Names<u16> {
        GreeterComponent: Say<u16>,
    }
}

pub struct App;

pub struct Shop;

delegate_components! {
    App {
        GreeterComponent: Say<u8>,
    }
}

delegate_components! {
    Shop {
        GreeterComponent: Names<u8>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

check_components! {
    Shop {
        GreeterComponent,
    }
}

fn main() {}
