//! A provider that requires another context over every lifetime, where that context has no wiring.
//!
//! `ViewAll` requires `for<'a> View<'a>: CanGreet`, and `View` wires no `GreeterComponent`. The
//! tool says that `View` is not a provider of `Greeter`. For a context without such a lifetime, it
//! names the entry that is missing.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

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
