//! A cycle in the wiring of a context that a provider requires over every lifetime.
//!
//! `ViewAll` requires `for<'a> View<'a>: CanGreet`, and the provider that `View` wires requires
//! `CanGreet` on `View` again. The tool says that the lookup leads back to itself. For a context
//! without such a lifetime, its help also names the provider `GreetAgain`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetAgain)]
#[uses(CanGreet)]
impl Greeter {
    fn greet(&self) {
        CanGreet::greet(self)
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

delegate_components! { <'a> View<'a> { GreeterComponent: GreetAgain } }

pub struct App;

delegate_components! { App { ViewerComponent: ViewAll } }

check_components! { App { ViewerComponent } }

fn main() {}
