//! A `#[check_providers]` table that lists one entry twice.
//!
//! Its check trait asserts `IsProviderFor` on the provider, and not `CanUseComponent` on the
//! context. So its impls are not the ones that `[CGP-E015]` recognizes, and rustc's `E0119` stays,
//! which names the generated `__CheckApp` with both carets on the table and not on the entry.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
