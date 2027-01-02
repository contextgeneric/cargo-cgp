//! An impl on a wrapper that bounds an associated type of its context over every lifetime.
//!
//! `Wrapper<C>` is `Served` where `for<'a> <C as CanView<'a>>::Out: Send` holds. The provider of
//! `App` reads a field `name` that `App` lacks. rustc names the two bounds alone. The tool follows
//! them to the consumer trait of `App`, and names the missing field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Viewer)]
pub trait CanView<'a> {
    type Out;

    fn view(&self) -> Self::Out;
}

#[cgp_impl(new ViewName)]
impl<'a> Viewer<'a> {
    type Out = u8;

    fn view(&self, #[implicit] name: &str) -> u8 {
        name.len() as u8
    }
}

#[derive(HasField)]
pub struct App {
    pub other: u8,
}

delegate_components! { App { ViewerComponent: ViewName } }

pub struct Wrapper<C>(pub C);

pub trait Served {}

impl<C> Served for Wrapper<C>
where
    C: for<'a> CanView<'a>,
    for<'a> <C as CanView<'a>>::Out: Send,
{
}

pub trait Serves: Served {}

impl Serves for Wrapper<App> {}

fn main() {}
