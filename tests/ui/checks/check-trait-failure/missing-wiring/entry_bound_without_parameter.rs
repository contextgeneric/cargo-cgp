//! A hand-written entry of a table without parameters, which asks for another entry that the table
//! lacks.
//!
//! The bound of the entry names no parameter, so the compiler reports it on the impl, and the check
//! of `App` passes. The output must name the entry for `SpareComponent`, and not the one for
//! `GreeterComponent`, which the impl writes.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E113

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

pub struct Bundle;

impl DelegateComponent<GreeterComponent> for Bundle
where
    Bundle: DelegateComponent<SpareComponent>,
{
    type Delegate = GreetHello;
}

impl<Context> IsProviderFor<GreeterComponent, Context> for Bundle {}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: Bundle,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
