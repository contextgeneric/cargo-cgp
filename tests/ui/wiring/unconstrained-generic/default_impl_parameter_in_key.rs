//! A provider impl with a parameter that only its `#[default_impl]`'s key uses.
//!
//! The key `Wrap<T>` binds `T` in the registration, and nothing binds it in the provider's own
//! impl. So the `E0207` is about that impl and not about the registration. `[CGP-E018]` declines,
//! as does `[CGP-E019]`, which leaves a parameter that a provider impl declares.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: none

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

pub struct Wrap<T>(pub T);

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

// MISTAKE: the provider's impl does not use `T`.
#[cgp_impl(new GreetAll)]
#[default_impl(Wrap<T> in DefaultImpls1<GreeterComponent>)]
impl<T> Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

fn main() {}
