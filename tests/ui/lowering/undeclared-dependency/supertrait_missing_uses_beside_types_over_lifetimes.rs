//! A requirement over every lifetime for a trait with a type, `for<'b> HasView<'b>`, in providers
//! that name the type for one lifetime and for each.
//!
//! The one declaration makes both types well-formed. rustc's errors on them stay beside the
//! `[CGP-E036]`, since the tool reads no type from a bound over every lifetime.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait HasView<'a> {
    type View;
}

#[cgp_component(Viewer)]
#[extend(for<'b> HasView<'b>)]
pub trait CanView {
    fn view(&self);
}

#[cgp_impl(new ViewOnce)]
impl Viewer {
    fn view(&self) {
        let _view: Option<<Self as HasView<'static>>::View> = None;
    }
}

#[cgp_impl(new ViewAlways)]
impl Viewer {
    fn view(&self) {
        let _view: Option<for<'c> fn(<Self as HasView<'c>>::View)> = None;
    }
}

fn main() {}
