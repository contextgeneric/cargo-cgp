//! A provider that requires another context over every lifetime, where that context lacks a field.
//!
//! `ViewAll` requires `for<'a> View<'a>: CanGreet`, and the provider that `View` wires reads a
//! field `name`, which `View` does not have. The tool names the missing field. Its chain also shows
//! the step from `View` to its own wiring, which it leaves out for a context without such a
//! lifetime.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        let _ = name;
    }
}

#[cgp_component(Viewer)]
pub trait CanView {
    fn view(&self);
}

#[cgp_impl(new ViewAll)]
impl Viewer
where
    for<'a> View<'a>: CanGreet,
{
    fn view(&self) {}
}

pub struct View<'a>(pub &'a str);

delegate_components! { <'a> View<'a> { GreeterComponent: GreetByName } }

pub struct App;

delegate_components! { App { ViewerComponent: ViewAll } }

check_components! { App { ViewerComponent } }

fn main() {}
