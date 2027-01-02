#![feature(prelude_import)]
//! Providers whose associated type `Named<Self>` needs `HasName` of the context, which they do not
//! declare.
//!
//! The bound is `Named`'s and not the component's. `MakeNamed`'s component requires nothing, so the
//! tool leaves its `E0277`s, which name the generated `__Context__`. `MakeAged` also lacks the
//! `HasAge` that its component requires. The tool reports that as `[CGP-E036]`, and the missing
//! `HasName` stays beside it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub struct Named<T: HasName>(pub T);
pub trait CanMake {
    type Output;
    fn make(&self) -> Option<Self::Output>;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: Maker<__Context__>,
{
    type Output = <__Context__ as Maker<__Context__>>::Output;
    fn make(&self) -> Option<Self::Output> {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()> {
    type Output;
    fn make(__context__: &__Context__) -> Option<Self::Output>;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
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
    __Context__: CanMake,
{
    type Output = <__Context__ as CanMake>::Output;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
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
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
impl<__Context__> Maker<__Context__> for MakeNamed {
    type Output = Named<__Context__>;
    fn make(__context__: &__Context__) -> Option<Self::Output> {
        None
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeNamed {}
///Provider `MakeNamed` for [`Maker`].
pub struct MakeNamed;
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
pub trait CanMakeAged: HasAge {
    type Output;
    fn make(&self);
}
impl<__Context__> CanMakeAged for __Context__
where
    __Context__: HasAge,
    __Context__: AgedMaker<__Context__>,
{
    type Output = <__Context__ as AgedMaker<__Context__>>::Output;
    fn make(&self) {
        <__Context__ as AgedMaker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMakeAged`]. A provider imports this trait's component key, [`AgedMakerComponent`], beside it.
pub trait AgedMaker<__Context__>: IsProviderFor<AgedMakerComponent, __Context__, ()>
where
    __Context__: HasAge,
{
    type Output;
    fn make(__context__: &__Context__);
}
impl<__Provider__, __Context__> AgedMaker<__Context__> for __Provider__
where
    __Context__: HasAge,
    __Provider__: DelegateComponent<AgedMakerComponent>
        + IsProviderFor<AgedMakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AgedMakerComponent,
    >>::Delegate: AgedMaker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        AgedMakerComponent,
    >>::Delegate as AgedMaker<__Context__>>::Output;
    fn make(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            AgedMakerComponent,
        >>::Delegate as AgedMaker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMakeAged`].
pub struct AgedMakerComponent;
impl<__Context__> AgedMaker<__Context__> for UseContext
where
    __Context__: HasAge,
    __Context__: CanMakeAged,
{
    type Output = <__Context__ as CanMakeAged>::Output;
    fn make(__context__: &__Context__) {
        <__Context__ as CanMakeAged>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<AgedMakerComponent, __Context__, ()> for UseContext
where
    __Context__: HasAge,
    __Context__: CanMakeAged,
{}
impl<__Context__, __Components__, __Path__> AgedMaker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasAge,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: AgedMaker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as AgedMaker<__Context__>>::Output;
    fn make(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AgedMaker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AgedMakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasAge,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AgedMakerComponent, __Context__, ()>
        + AgedMaker<__Context__>,
{}
impl<__Context__> AgedMaker<__Context__> for MakeAged {
    type Output = Named<__Context__>;
    fn make(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<AgedMakerComponent, __Context__, ()> for MakeAged {}
///Provider `MakeAged` for [`AgedMaker`].
pub struct MakeAged;
fn main() {}
