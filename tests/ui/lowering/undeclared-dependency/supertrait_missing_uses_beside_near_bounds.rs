//! Providers that lack a requirement of their component, and beside it a bound of a type that they
//! write: by the same trait with another argument, by another trait of the same name, by a trait
//! behind the required one, and by a supertrait of the required one.
//!
//! `#[uses]` for the requirement satisfies the supertrait alone, so the `[CGP-E036]` explains that
//! error and drops it. The other three stay as rustc wrote them, on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<Item> {
    fn tag(&self) -> u8;
}

pub struct Tagged<T: TagFor<u8>>(pub T);

#[cgp_component(TagMaker)]
#[extend(TagFor<u32>)]
pub trait CanMakeTag {
    type Output;

    fn make_tag(&self);
}

#[cgp_impl(new MakeTagged)]
impl TagMaker {
    type Output = Tagged<Self>;

    fn make_tag(&self) {}
}

pub mod first {
    pub trait HasLabel {
        fn label(&self) -> u8;
    }
}

pub mod second {
    pub trait HasLabel {
        fn label(&self) -> u8;
    }
}

pub struct Labelled<T: second::HasLabel>(pub T);

#[cgp_component(LabelMaker)]
#[extend(first::HasLabel)]
pub trait CanMakeLabel {
    type Output;

    fn make_label(&self);
}

#[cgp_impl(new MakeLabelled)]
impl LabelMaker {
    type Output = Labelled<Self>;

    fn make_label(&self) {}
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_fn]
#[uses(HasName)]
pub fn describe(&self) -> bool {
    self.name().is_empty()
}

pub struct Named<T: HasName>(pub T);

#[cgp_component(NameMaker)]
#[extend(Describe)]
pub trait CanMakeName {
    type Output;

    fn make_name(&self);
}

#[cgp_impl(new MakeNamed)]
impl NameMaker {
    type Output = Named<Self>;

    fn make_name(&self) {}
}

pub trait HasBase {
    fn base(&self) -> u8;
}

pub trait HasMore: HasBase {
    fn more(&self) -> u8;
}

pub struct Based<T: HasBase>(pub T);

#[cgp_component(BaseMaker)]
#[extend(HasMore)]
pub trait CanMakeBase {
    type Output;

    fn make_base(&self);
}

#[cgp_impl(new MakeBased)]
impl BaseMaker {
    type Output = Based<Self>;

    fn make_base(&self) {}
}

fn main() {}
