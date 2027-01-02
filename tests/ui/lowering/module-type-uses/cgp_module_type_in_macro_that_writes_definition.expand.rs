#![feature(prelude_import)]
//! Two macros of the program write a whole `#[cgp_fn]` that names the module type `Slot` without
//! its context: one has the name in its own text, and one takes it as an argument. CGP's macros run
//! on the definitions after these macros, so their calls have no part in the mistake. Each
//! `[CGP-E074]` must propose `Slot::<Self>`, and must not blame the macro.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
mod __has_unit_type {
    ///Component marker for [`HasUnitType`](super::HasUnitType).
    pub struct UnitTypeProviderComponent;
    ///The short name of the key of [`HasUnitType`](super::HasUnitType), for a `type` statement.
    pub mod unit_type_provider {
        ///The short name of [`UnitTypeProviderComponent`](super::UnitTypeProviderComponent), for a `type` statement.
        pub type Unit = super::UnitTypeProviderComponent;
    }
}
pub use __has_unit_type::UnitTypeProviderComponent;
pub use __has_unit_type::unit_type_provider;
impl IsTypeComponent for unit_type_provider::Unit {}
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
impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
    type Unit = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{
    type Unit = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{}
mod slot_types {
    use super::HasUnitType;
    #[doc(hidden)]
    pub mod slot_types_types {
        #[allow(unused_imports)]
        use super::*;
        pub enum Slot<Unit> {
            Inside { unit: Unit },
            Outside,
        }
    }
    pub type Slot<Context> = slot_types_types::Slot<<Context as HasUnitType>::Unit>;
    ///The trait for the `slot_types` module.
    pub trait HasSlotTypes: HasUnitType {
        ///The `Slot` type.
        type Slot;
    }
    impl<__Context__> HasSlotTypes for __Context__
    where
        Self: HasUnitType,
    {
        ///The `Slot` type.
        type Slot = Slot<Self>;
    }
}
pub use slot_types::*;
macro_rules! leaving {
    ($leave:ident) => {
        #[cgp_fn] #[use_type(HasUnitType.Unit)] pub fn $leave (& self) { let _slot =
        Slot::Outside; }
    };
}
///The trait for the `leave` operation.
pub trait Leave: HasUnitType {
    ///The `leave` operation.
    fn leave(&self);
}
impl<__Context__> Leave for __Context__
where
    Self: HasUnitType,
{
    fn leave(&self) {
        let _slot = Slot::Outside;
    }
}
macro_rules! leaving_type {
    ($slot:ident) => {
        #[cgp_fn] #[use_type(HasUnitType.Unit)] pub fn leave_type(& self) { let _slot =
        $slot ::Outside; }
    };
}
///The trait for the `leave_type` operation.
pub trait LeaveType: HasUnitType {
    ///The `leave_type` operation.
    fn leave_type(&self);
}
impl<__Context__> LeaveType for __Context__
where
    Self: HasUnitType,
{
    fn leave_type(&self) {
        let _slot = Slot::Outside;
    }
}
fn main() {}
