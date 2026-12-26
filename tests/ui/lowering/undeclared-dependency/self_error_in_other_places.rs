//! `Self::Error` without its import in more places outside a method: the header of a provider, a
//! bound on a provider's parameter, a constant, the `where` clause and the `#[uses]` of a
//! `#[cgp_fn]`, and a component's `where` clause and associated type.
//!
//! Each definition gets one `[CGP-E035]`. The component gets two, since its `where` clause is found
//! in the impl that the macro copies it into, and the bound of its type in the trait.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Loader)]
pub trait CanLoad<Item> {
    const LIMIT: Option<u8>;

    fn load(&self);
}

#[cgp_impl(new LoadError)]
impl Loader<Self::Error> {
    const LIMIT: Option<u8> = None;

    fn load(&self) {}
}

#[cgp_impl(new LoadInto<Target>)]
impl<Item, Target: From<Self::Error>> Loader<Item> {
    const LIMIT: Option<u8> = None;

    fn load(&self) {}
}

#[cgp_impl(new LoadSized)]
impl Loader<u16> {
    const LIMIT: Option<u8> = Some(size_of::<Self::Error>() as u8);

    fn load(&self) {}
}

#[cgp_fn]
pub fn describe(&self) -> bool
where
    Self::Error: Clone,
{
    true
}

#[cgp_fn]
#[uses(CanRaiseError<Self::Error>)]
pub fn raise_again(&self) -> bool {
    true
}

#[cgp_component(Maker)]
pub trait CanMake
where
    Self::Error: Clone,
{
    type Output: From<Self::Error>;

    fn make(&self);
}

fn main() {}
