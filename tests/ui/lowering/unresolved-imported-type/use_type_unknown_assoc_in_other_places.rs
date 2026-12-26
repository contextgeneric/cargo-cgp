//! A misspelled `#[use_type]` import whose type is used outside a method: in the `where` clause of
//! a provider and of a `#[cgp_fn]`, in a provider's header, and in the bound of a component's type.
//!
//! Each use gets the `help` that renames the import, in place of rustc's, which respells the use
//! alone.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Loader)]
pub trait CanLoad<Item> {
    fn load(&self);
}

#[cgp_impl(new LoadWhere)]
#[use_type(HasScalarType.Scalr)]
impl Loader<u8>
where
    Scalr: Clone,
{
    fn load(&self) {}
}

#[cgp_impl(new LoadScalar)]
#[use_type(HasScalarType.Scalr)]
impl Loader<Scalr> {
    fn load(&self) {}
}

#[cgp_fn]
#[use_type(HasScalarType.Scalr)]
pub fn describe(&self) -> bool
where
    Scalr: Clone,
{
    true
}

#[cgp_component(Maker)]
#[use_type(HasScalarType.Scalr)]
pub trait CanMake {
    type Output: From<Scalr>;

    fn make(&self);
}

fn main() {}
