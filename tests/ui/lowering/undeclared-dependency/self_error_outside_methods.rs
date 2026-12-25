//! `Self::Error` without its import in a provider's associated type and in its `where` clause.
//!
//! The tool looks for the use inside a method alone, so it leaves rustc's `E0220`, which names the
//! generated `__Context__`, although `#[use_type(HasErrorType.Error)]` is the fix here too.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
