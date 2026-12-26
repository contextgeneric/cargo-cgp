//! A hand-written entry of a table without parameters, which asks for another entry that the table
//! lacks.
//!
//! The bound of the entry names no parameter, so the compiler reports it on the impl, and the check
//! of `App` passes. rustc's error names the missing entry, the one for `SpareComponent`. The tool
//! says in its place that `Bundle` has no wiring for `GreeterComponent`, which is the entry that
//! the impl writes, so its text lacks the cause.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E113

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
