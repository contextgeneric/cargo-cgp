//! A provider that requires its inner provider for a context over every lifetime.
//!
//! `ViewWith` requires `Inner: for<'a> Greeter<View<'a>>`, and the inner provider that `App` wires
//! reads a field `count`, which `View` does not have. The tool names the missing field. Its help
//! leaves out the type `u32`, which it writes for a context without such a lifetime.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetCount)]
impl Greeter {
    fn greet(&self, #[implicit] count: &u32) {
        let _ = count;
    }
}

#[cgp_component(Viewer)]
pub trait CanView {
    fn view(&self);
}

#[cgp_impl(new ViewWith<Inner>)]
impl<Inner> Viewer
where
    Inner: for<'a> Greeter<View<'a>>,
{
    fn view(&self) {}
}

#[derive(HasField)]
pub struct View<'a> {
    pub text: &'a str,
}

pub struct App;

delegate_components! { App { ViewerComponent: ViewWith<GreetCount> } }

check_components! { App { ViewerComponent } }

fn main() {}
