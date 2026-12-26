//! A provider that requires a namespace entry of a table other than its context.
//!
//! `GreetByLabel<Labels>` looks a label up in `DefaultNamespace`, at `@app.Label`, for the table
//! `Labels`. Nothing registers that path. An entry in `Labels` would not meet the bound, which asks
//! for one in the namespace, so the tool states the bound as it is.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct Label;

pub struct Labels;

#[cgp_impl(new GreetByLabel<Table>)]
impl<Table> Greeter
where
    Path!(@app.Label): DefaultNamespace<Table>,
{
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetByLabel<Labels>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
