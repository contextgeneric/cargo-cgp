//! A hand-written entry that asks for another entry of the same table, which the table lacks.
//!
//! The entry of `Bundle` for `GreeterComponent` holds only beside one for `SpareComponent`. The
//! lookup of that one is on `Bundle`, which has an impl of `DelegateComponent` of its own. But
//! `DelegateComponent` is no provider trait, so the lookup is a bound, and the cause names the
//! missing entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E114

use cgp::core::component::{DelegateComponent, IsProviderFor};
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct SpareComponent;

pub struct Bundle<Tone>(pub Tone);

impl<Tone> DelegateComponent<GreeterComponent> for Bundle<Tone>
where
    Bundle<Tone>: DelegateComponent<SpareComponent>,
{
    type Delegate = GreetHello;
}

impl<Tone, Context> IsProviderFor<GreeterComponent, Context> for Bundle<Tone> {}

pub struct Polite;

pub struct App;

delegate_components! {
    App {
        GreeterComponent: Bundle<Polite>,
    }
}

pub fn greet() {
    App.greet();
}

fn main() {}
