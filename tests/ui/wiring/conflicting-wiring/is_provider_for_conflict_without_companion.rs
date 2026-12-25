//! Conflicts on `IsProviderFor` that no other conflict of the same two items restates.
//!
//! The tool drops an `E0119` on `IsProviderFor` only when the two items also conflict on one other
//! trait. `GreetHello` implements the component and delegates it, so its items implement different
//! traits, `Greeter` and `DelegateComponent`. `Hand` implements `IsProviderFor` twice by hand and
//! nothing beside it. So each error stays as rustc wrote it.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: none

use core::marker::PhantomData;

use cgp::core::component::IsProviderFor;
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

pub struct GreetWith<T>(pub PhantomData<T>);

#[cgp_provider]
impl<Context, T> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) -> String {
        "hi".to_owned()
    }
}

// MISTAKE: the provider implements the component and delegates it.
delegate_components! {
    GreetHello {
        GreeterComponent: GreetWith<u8>,
    }
}

pub struct Hand;

// MISTAKE: the marker is implemented twice by hand.
impl<Context> IsProviderFor<GreeterComponent, Context, ()> for Hand {}

impl<Context> IsProviderFor<GreeterComponent, Context, ()> for Hand {}

fn main() {}
