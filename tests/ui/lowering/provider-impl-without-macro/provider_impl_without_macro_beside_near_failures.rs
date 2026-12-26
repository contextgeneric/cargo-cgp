//! Providers whose impls lack `#[cgp_provider]`, beside checks that would fail with the macro too.
//!
//! `GreetHello` is no provider of `Runner`, and `RunHere` serves the context `Here` alone. The impl
//! for `GreetWith<u8>` does not serve `GreetWith<u16>`, and `ShowAs<u8>` does not show a `u16`. The
//! macro would not help any of them, so each failure stays beside the `[CGP-E039]` of its provider.
//! The last two are the `[CGP-E002]` of the text rewrite, whose notes list unrelated providers.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E002 CGP-E039 CGP-E101 CGP-E102 CGP-E115 CGP-E127

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

pub struct GreetHello;

impl<Context> Greeter<Context> for GreetHello {
    fn greet(_context: &Context) {}
}

pub struct GreetWith<T>(pub T);

impl<Context> Greeter<Context> for GreetWith<u8> {
    fn greet(_context: &Context) {}
}

pub struct ShowAs<Value>(pub Value);

impl<Context, Value> Shower<Context, Value> for ShowAs<Value> {
    fn show(_context: &Context, _value: Value) {}
}

pub struct RunHere;

impl Runner<Here> for RunHere {
    fn run(_context: &Here) {}
}

pub struct Here;

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetWith<u16>,
        ShowerComponent: ShowAs<u8>,
        RunnerComponent: GreetHello,
    }
}

check_components! {
    App {
        GreeterComponent,
        ShowerComponent: u16,
        RunnerComponent,
    }
}

pub struct There;

delegate_components! {
    There {
        RunnerComponent: RunHere,
    }
}

check_components! {
    There {
        RunnerComponent,
    }
}

fn main() {}
