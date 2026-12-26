//! A provider header whose derived component name is another struct of the program, with the
//! provider wired and called.
//!
//! The header is `[CGP-E070]`. The call fails for the header alone, and keeps rustc's `E0599`,
//! which names the unmet `GreetHello: IsProviderFor<GreetKey, App>`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: GreetKey,
    provider: Greeter,
}]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreeterComponent;

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        GreetKey: GreetHello,
    }
}

fn main() {
    App.greet();
}
