//! A context joining a namespace that does not inherit the namespace its component is prefixed into.
//!
//! `[CGP-E113]` on `GreeterComponent`, with a `help` naming the `@app.GreeterComponent` entry the
//! lookup never reaches, since only `DefaultNamespace` routes the component there. A second `help`
//! says to make `AppNamespace` inherit `DefaultNamespace`, which routes the entry.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new AppNamespace {}
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;

        @app.GreeterComponent: GreetHello,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
