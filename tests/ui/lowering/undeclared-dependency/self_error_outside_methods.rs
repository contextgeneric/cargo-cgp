//! `Self::Error` without its import in a provider's associated type and in its `where` clause.
//!
//! Each provider gets a `[CGP-E035]` that names the import, `#[use_type(HasErrorType.Error)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Maker)]
pub trait CanMake {
    type Output;

    fn make(&self) -> Option<Self::Output>;
}

#[cgp_impl(new MakeError)]
impl Maker {
    type Output = Self::Error;

    fn make(&self) -> Option<Self::Output> {
        None
    }
}

#[cgp_impl(new MakeWhere)]
impl Maker
where
    Self::Error: Clone,
{
    type Output = u8;

    fn make(&self) -> Option<Self::Output> {
        None
    }
}

fn main() {}
