//! A provider that lacks the `HasAge` of its component, whose method returns an
//! `Option<Aged<Self>>` that needs `HasAge` too.
//!
//! The `[CGP-E036]` names the import that fixes the whole provider. The tool leaves the errors
//! inside a method's body out of it, so rustc's `E0277` on `None` stays beside the report.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

pub struct Aged<T: HasAge>(pub T);

#[cgp_component(Maker)]
#[extend(HasAge)]
pub trait CanMake {
    type Output;

    fn make(&self) -> Option<Self::Output>;
}

#[cgp_impl(new MakeAged)]
impl Maker {
    type Output = Aged<Self>;

    fn make(&self) -> Option<Self::Output> {
        None
    }
}

fn main() {}
