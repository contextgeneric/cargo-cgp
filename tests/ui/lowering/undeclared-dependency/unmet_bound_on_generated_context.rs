//! A `#[cgp_fn]` and a component whose signatures hold `Named<Self>`, a type that needs `HasName`
//! of the context.
//!
//! No provider sits at these carets, so the errors are no undeclared requirement of a component,
//! and the tool leaves rustc's `E0277`s. They name the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub struct Named<T: HasName>(pub core::marker::PhantomData<T>);

#[cgp_fn]
pub fn make_named(&self) -> Option<Named<Self>> {
    None
}

#[cgp_component(Maker)]
pub trait CanMake {
    fn make(&self) -> Option<Named<Self>>;
}

fn main() {}
