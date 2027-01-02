//! Wiring keys that name no component, and that no consumer trait explains.
//!
//! `Missing` has no `Component` suffix, and no consumer trait is named `Absent`, which
//! `AbsentComponent` would be guessed from. The tool knows no component to offer for either, so it
//! leaves the `E0425` of each as rustc wrote it and drops rustc's repeat at the same key. rustc
//! suggests a type parameter, which does not fit a wiring key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Person;

delegate_components! {
    Person {
        Missing: GreetHello,
        AbsentComponent: GreetHello,
    }
}

fn main() {}
