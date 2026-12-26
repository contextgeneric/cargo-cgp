//! A `#[check_providers]` table that lists one entry twice.
//!
//! Its check trait asserts `IsProviderFor` on the provider, and not `CanUseComponent` on the
//! context. The `[CGP-E015]` names the entry and the context all the same, and not the generated
//! `__CheckApp`. Both carets stay on the provider in the attribute, where the macro puts every
//! check of it.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Greeter)]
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

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the table lists `GreeterComponent` twice.
check_components! {
    #[check_providers(GreetHello)]
    App {
        GreeterComponent,
        GreeterComponent,
    }
}

fn main() {}
