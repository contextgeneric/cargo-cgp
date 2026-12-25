#![feature(prelude_import)]
//! A misspelled `#[use_type]` import from a trait with a method that returns an `impl Trait`, and
//! one from an ordinary abstract type.
//!
//! The compiler gives `HasScalarType` a type without a name for the method's result. The tool asks
//! each type of the trait for its name, which panics. It contains the panic and leaves both errors
//! as rustc wrote them, whose help respells the use and leaves the import wrong.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasScalarType {
    type Scalar;
    fn scalars(&self) -> impl Iterator<Item = Self::Scalar>;
}
pub trait HasUnitType {
    type Unit;
}
impl<__Context__> HasUnitType for __Context__
where
    __Context__: UnitTypeProvider<__Context__>,
{
    type Unit = <__Context__ as UnitTypeProvider<__Context__>>::Unit;
}
///Provider trait for [`HasUnitType`]. A provider imports this trait's component key, [`UnitTypeProviderComponent`], beside it.
pub trait UnitTypeProvider<
    __Context__,
>: IsProviderFor<UnitTypeProviderComponent, __Context__, ()> {
    type Unit;
}
impl<__Provider__, __Context__> UnitTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UnitTypeProviderComponent>
        + IsProviderFor<UnitTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
///Component marker for [`HasUnitType`].
pub struct UnitTypeProviderComponent;
impl<__Context__> UnitTypeProvider<__Context__> for UseContext
where
    __Context__: HasUnitType,
{
    type Unit = <__Context__ as HasUnitType>::Unit;
}
impl<__Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasUnitType,
{}
impl<__Context__, __Components__, __Path__> UnitTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
        + UnitTypeProvider<__Context__>,
{}
impl<Unit, __Context__> UnitTypeProvider<__Context__> for UseType<Unit> {
    type Unit = Unit;
}
impl<Unit, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseType<Unit> {}
impl<__Provider__, Unit, __Context__> UnitTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = Unit>,
{
    type Unit = Unit;
}
impl<
    __Provider__,
    Unit,
    __Context__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = Unit>,
{}
///The trait for the `get_scalar` operation.
pub trait GetScalar: HasScalarType {
    ///The `get_scalar` operation.
    fn get_scalar(&self) -> <Self as HasScalarType>::Scalr;
}
impl<__Context__> GetScalar for __Context__
where
    Self: HasScalarType,
{
    fn get_scalar(&self) -> <Self as HasScalarType>::Scalr {
        ::core::panicking::todo_default_msg()
    }
}
///The trait for the `get_unit` operation.
pub trait GetUnit: HasUnitType {
    ///The `get_unit` operation.
    fn get_unit(&self) -> <Self as HasUnitType>::Unti;
}
impl<__Context__> GetUnit for __Context__
where
    Self: HasUnitType,
{
    fn get_unit(&self) -> <Self as HasUnitType>::Unti {
        ::core::panicking::todo_default_msg()
    }
}
fn main() {}
