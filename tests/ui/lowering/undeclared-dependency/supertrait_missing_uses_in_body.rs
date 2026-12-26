//! A provider that lacks the `HasAge` of its component, whose method returns an
//! `Option<Aged<Self>>` that needs `HasAge` too.
//!
//! rustc reports the bound on the provider, on its associated type, and on `None` in the method's
//! body. One `[CGP-E036]` names the declaration that satisfies all of them.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
