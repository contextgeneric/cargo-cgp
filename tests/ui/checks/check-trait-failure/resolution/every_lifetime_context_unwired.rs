//! A provider that requires another context over every lifetime, where that context has no wiring.
//!
//! `ViewAll` requires `for<'a> View<'a>: CanGreet`, and `View` wires no `GreeterComponent`. The
//! tool names the entry that is missing, as it does for a context without such a lifetime.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E113

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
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

pub struct App;

delegate_components! { App { ViewerComponent: ViewAll } }

check_components! { App { ViewerComponent } }

fn main() {}
