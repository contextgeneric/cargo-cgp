//! A provider that requires a key of a namespace to have a certain provider, where the namespace
//! gives it another one.
//!
//! `GreetByLabel` requires `Path!(@app.Label): ShopNs<Self, Delegate = Wanted>`, and `ShopNs` gives
//! `@app.Label` the provider `Given`. The entry is there, so the tool names the mismatch of
//! `Delegate`, and not a missing entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Wanted;
pub struct Given;

cgp_namespace! {
    new ShopNs {
        @app.Label: Given,
    }
}

#[cgp_impl(new GreetByLabel)]
impl Greeter
where
    Path!(@app.Label): ShopNs<Self, Delegate = Wanted>,
{
    fn greet(&self) {}
}

pub struct Label;
pub struct App;

delegate_components! { App { GreeterComponent: GreetByLabel } }

check_components! { App { GreeterComponent } }

fn main() {}
