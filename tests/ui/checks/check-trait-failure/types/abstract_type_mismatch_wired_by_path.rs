//! An abstract type that a context wires by a path, to another type than a provider needs.
//!
//! `HasNameType` registers its component at `@app` in `DefaultNamespace`, which `App` joins. The
//! namespace redirects the component's key, so an entry by that key would conflict, and the type
//! can change only at the path. The headline gives both types, and no help names an entry to write.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::prelude::*;

#[cgp_type]
#[prefix(@app in DefaultNamespace)]
pub trait HasNameType {
    type Name;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByNumber)]
#[use_type(HasNameType.{Name = u32})]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @app.NameTypeProviderComponent: UseType<String>,
        GreeterComponent: GreetByNumber,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
