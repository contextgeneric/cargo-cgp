#![feature(prelude_import)]
//! A provider that lacks the `HasAge` of its component, whose method returns an
//! `Option<Aged<Self>>` that needs `HasAge` too.
//!
//! rustc reports the bound on the provider, on its associated type, and on `None` in the method's
//! body. One `[CGP-E036]` names the declaration that satisfies all of them.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasAge {
    fn age(&self) -> &u8;
}
impl<__Context__> HasAge for __Context__
where
    __Context__: HasField<Symbol!("age"), Value = u8>,
{
    fn age(&self) -> &u8 {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("age")>)
    }
}
pub struct Aged<T: HasAge>(pub T);
pub trait CanMake: HasAge {
    type Output;
    fn make(&self) -> Option<Self::Output>;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: HasAge,
    __Context__: Maker<__Context__>,
{
    type Output = <__Context__ as Maker<__Context__>>::Output;
    fn make(&self) -> Option<Self::Output> {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()>
where
    __Context__: HasAge,
{
    type Output;
    fn make(__context__: &__Context__) -> Option<Self::Output>;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Context__: HasAge,
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__: HasAge,
    __Context__: CanMake,
{
    type Output = <__Context__ as CanMake>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: HasAge,
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasAge,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Maker<__Context__>>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasAge,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
impl<__Context__> Maker<__Context__> for MakeAged {
    type Output = Aged<__Context__>;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        None
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeAged {}
///Provider `MakeAged` for [`Maker`].
pub struct MakeAged;
fn main() {}
