//! A provider-trait impl without `#[cgp_provider]`, wired on two contexts and called on each.
//!
//! `Direct` wires `GreetRaw` by an entry, and `Joined` through a namespace. The impl is
//! `[CGP-E039]`. Each call keeps rustc's `E0599`, which names the unmet
//! `GreetRaw: IsProviderFor<GreeterComponent, …>`. Neither is `[CGP-E128]`, since the macro gave
//! each context its own `IsProviderFor` impl: `Direct` one for the component, and `Joined` one for
//! every key.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E039

use cgp::prelude::*;

cgp_namespace! {
    new AppNamespace {
        GreeterComponent: GreetRaw,
    }
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct GreetRaw;

impl<Context> Greeter<Context> for GreetRaw {
    fn greet(_context: &Context) -> String {
        "hello".to_owned()
    }
}

pub struct Direct;

delegate_components! {
    Direct {
        GreeterComponent: GreetRaw,
    }
}

pub struct Joined;

delegate_components! {
    Joined {
        namespace AppNamespace;
    }
}

fn main() {
    Direct.greet();
    Joined.greet();
}
