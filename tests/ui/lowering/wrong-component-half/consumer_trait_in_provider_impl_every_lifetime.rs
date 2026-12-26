//! A `#[cgp_impl]` header that names the consumer trait, on a provider that is required for a
//! context over every lifetime.
//!
//! `ViewWith` requires `Inner: for<'a> Greeter<View<'a>>`. The impl of `GreetUnit` names
//! `CanGreet`, and needs a `Unit` of `u8` where it is `u16`. The tool panics on the lifetime of
//! `View<'a>`, so rustc's error on the check stays beside the `[CGP-E032]`, with a note that asks
//! to report a bug.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E032

use cgp::prelude::*;

pub trait HasUnit {
    type Unit;
}

impl<T> HasUnit for T {
    type Unit = u16;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetUnit)]
impl CanGreet
where
    Self: HasUnit<Unit = u8>,
{
    fn greet(&self) {}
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

pub struct View<'a>(pub &'a str);

pub struct App;

delegate_components! { App { ViewerComponent: ViewWith<GreetUnit> } }

check_components! { App { ViewerComponent } }

fn main() {}
