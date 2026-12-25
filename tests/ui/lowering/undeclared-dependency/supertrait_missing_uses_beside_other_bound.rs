//! Providers whose associated type `Named<Self>` needs `HasName` of the context, which they do not
//! declare.
//!
//! The bound is `Named`'s and not the component's. `MakeNamed`'s component requires nothing, so the
//! tool leaves its `E0277`s. `MakeAged` also lacks the `HasAge` that its component requires. The
//! tool reports that as `[CGP-E036]` and drops every later `E0277` on `__Context__` outside the
//! provider's method bodies. So the missing `HasName` shows only once `HasAge` is declared.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub struct Named<T: HasName>(pub T);

#[cgp_component(Maker)]
pub trait CanMake {
    type Output;

    fn make(&self) -> Option<Self::Output>;
}

#[cgp_impl(new MakeNamed)]
impl Maker {
    type Output = Named<Self>;

    fn make(&self) -> Option<Self::Output> {
        None
    }
}

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

#[cgp_component(AgedMaker)]
#[extend(HasAge)]
pub trait CanMakeAged {
    type Output;

    fn make(&self);
}

#[cgp_impl(new MakeAged)]
impl AgedMaker {
    type Output = Named<Self>;

    fn make(&self) {}
}

fn main() {}
