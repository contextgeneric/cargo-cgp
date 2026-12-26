//! Provider headers whose derived component name is another struct of the program, with the
//! providers wired and checked.
//!
//! Each header is `[CGP-E070]`, whose fix names the key in the attribute. The macro wrote the
//! provider's `IsProviderFor` impl for the other struct, so the checks of `GreetKey` and `ShowKey`
//! fail for that alone, and stay as the `[CGP-E002]` of the text rewrite. `GreetWith` is no
//! provider of `Runner` in any case, which the last error says.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E002 CGP-E070 CGP-E101 CGP-E102 CGP-E115

use cgp::prelude::*;

#[cgp_component {
    name: GreetKey,
    provider: Greeter,
}]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component {
    name: ShowKey,
    provider: Shower,
}]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self);
}

pub struct GreeterComponent;

pub struct ShowerComponent<Style>(pub Style);

#[cgp_impl(new GreetWith<T>)]
impl<T> Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new ShowAs<Value>)]
impl<Value> Shower<Value> {
    fn show(&self, _value: Value) {}
}

pub struct App;

delegate_components! {
    App {
        GreetKey: GreetWith<u8>,
        ShowKey: ShowAs<u8>,
        RunnerComponent: GreetWith<u8>,
    }
}

check_components! {
    App {
        GreetKey,
        ShowKey: u8,
        RunnerComponent,
    }
}

fn main() {}
