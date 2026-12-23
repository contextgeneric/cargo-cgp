//! A provider-trait impl without `#[cgp_provider]`, beside a check that fails on another provider.
//!
//! `GreetHello`'s impl lacks the macro, which is `[CGP-E039]`. The check of `SayGoodbye` fails on
//! an `IsProviderFor` bound as well, because `SayGoodbye` provides another component. The tool
//! drops such a failure only when it names the provider of a `[CGP-E039]`. `SayGoodbye` is another
//! provider, so its failure keeps a report of its own.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E002 CGP-E039 CGP-E102 CGP-E115

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Farewell)]
pub trait CanSayFarewell {
    fn farewell(&self) -> String;
}

pub struct GreetHello;

impl<Context> Greeter<Context> for GreetHello {
    fn greet(_context: &Context) -> String {
        "hello".to_owned()
    }
}

#[cgp_impl(new SayGoodbye)]
impl Farewell {
    fn farewell(&self) -> String {
        "goodbye".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: SayGoodbye,
        FarewellComponent: SayGoodbye,
    }
}

check_components! {
    #[check_providers(SayGoodbye)]
    App {
        GreeterComponent,
    }
}

fn main() {}
