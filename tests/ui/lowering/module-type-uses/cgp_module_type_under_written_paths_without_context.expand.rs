#![feature(prelude_import)]
//! Plain code names a module type without its context under the name that an import gives it, and
//! by a path with several parts. Each `[CGP-E074]` must name the type `Slot`, and its `help` must
//! write the context after the name that the code uses, as `Place::<App>` and `super::Slot::<App>`.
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
pub struct App;
impl DelegateComponent<UnitTypeProviderComponent> for App {
    type Delegate = UseType<u64>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<UnitTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<u64>: IsProviderFor<UnitTypeProviderComponent, __Context__, __Params__>,
{}
pub mod renamed {
    use super::{App, Slot as Place};
    pub fn is_outside(place: &Place<App>) -> bool {
        if let Place::Outside = place { true } else { false }
    }
}
pub mod by_path {
    use super::App;
    pub fn is_outside(slot: &super::Slot<App>) -> bool {
        if let super::Slot::Outside = slot { true } else { false }
    }
}
fn main() {}
