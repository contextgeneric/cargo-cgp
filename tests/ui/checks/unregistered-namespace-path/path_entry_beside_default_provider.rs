//! An entry at a registered path, on a context that joins no namespace and wires by its key a
//! component with a default provider in `DefaultNamespace`.
//!
//! `UnitTypeProviderComponent` registers the path `@app.types` in `DefaultNamespace`, which `App`
//! does not join, so no lookup reaches its entry there. Joining the namespace is no fix here:
//! `GreetHello` is the provider of `GreeterComponent` in it, so the join would conflict with the
//! entry of `App` for that key. The help therefore binds the missing type alone.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasUnitType {
    type Unit;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
#[default_impl(GreeterComponent in DefaultNamespace)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_impl(new GreetHowdy)]
impl Greeter {
    fn greet(&self) -> String {
        "howdy".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHowdy,
        @app.types.UnitTypeProviderComponent: UseType<u8>,
    }
}

check_components! {
    App {
        UnitTypeProviderComponent,
    }
}

fn main() {}
