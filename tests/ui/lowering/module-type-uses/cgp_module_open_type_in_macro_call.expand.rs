#![feature(prelude_import)]
//! Three bodies open the module type `Slot` and name its variant inside the call of another macro:
//! `matches!` in a `#[cgp_fn]`, `vec!` in a second one, and `matches!` in a `#[cgp_impl]`.
//! `#[use_type]` writes the context into the names of an open type, and it does not read the tokens
//! of a macro's call, so the variant stays without its context. Each `[CGP-E074]` must say so in a
//! note that names the macro, and the `help` must write the context, as `Slot::<Self>`.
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
///The trait for the `is_inside` operation.
pub trait IsInside: HasSlotTypes {
    ///The `is_inside` operation.
    fn is_inside(&self, slot: &<Self as HasSlotTypes>::Slot) -> bool;
}
impl<__Context__> IsInside for __Context__
where
    Self: HasSlotTypes<Slot = Slot<Self>>,
{
    fn is_inside(&self, slot: &<Self as HasSlotTypes>::Slot) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match slot {
            Slot::Inside { .. } => true,
            _ => false,
        }
    }
}
///The trait for the `slots_of` operation.
pub trait SlotsOf: HasSlotTypes + HasUnitType {
    ///The `slots_of` operation.
    fn slots_of(
        &self,
        unit: <Self as HasUnitType>::Unit,
    ) -> Vec<<Self as HasSlotTypes>::Slot>;
}
impl<__Context__> SlotsOf for __Context__
where
    Self: HasSlotTypes<Slot = Slot<Self>>,
    Self: HasUnitType,
{
    fn slots_of(
        &self,
        unit: <Self as HasUnitType>::Unit,
    ) -> Vec<<Self as HasSlotTypes>::Slot> {
        ::alloc::boxed::box_assume_init_into_vec_unsafe(
            ::alloc::intrinsics::write_box_via_move(
                ::alloc::boxed::Box::new_uninit(),
                [Slot::Inside { unit }],
            ),
        )
    }
}
pub trait CanCheckSlot: HasSlotTypes {
    fn check_slot(&self, slot: &<Self as HasSlotTypes>::Slot) -> bool;
}
impl<__Context__> CanCheckSlot for __Context__
where
    __Context__: HasSlotTypes,
    __Context__: SlotChecker<__Context__>,
{
    fn check_slot(&self, slot: &<Self as HasSlotTypes>::Slot) -> bool {
        <__Context__ as SlotChecker<__Context__>>::check_slot(self, slot)
    }
}
///Provider trait for [`CanCheckSlot`]. A provider imports this trait's component key, [`SlotCheckerComponent`], beside it.
pub trait SlotChecker<__Context__>: IsProviderFor<SlotCheckerComponent, __Context__, ()>
where
    __Context__: HasSlotTypes,
{
    fn check_slot(
        __context__: &__Context__,
        slot: &<__Context__ as HasSlotTypes>::Slot,
    ) -> bool;
}
impl<__Provider__, __Context__> SlotChecker<__Context__> for __Provider__
where
    __Context__: HasSlotTypes,
    __Provider__: DelegateComponent<SlotCheckerComponent>
        + IsProviderFor<SlotCheckerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        SlotCheckerComponent,
    >>::Delegate: SlotChecker<__Context__>,
{
    fn check_slot(
        __context__: &__Context__,
        slot: &<__Context__ as HasSlotTypes>::Slot,
    ) -> bool {
        <<__Provider__ as DelegateComponent<
            SlotCheckerComponent,
        >>::Delegate as SlotChecker<__Context__>>::check_slot(__context__, slot)
    }
}
///Component marker for [`CanCheckSlot`].
pub struct SlotCheckerComponent;
impl<__Context__> SlotChecker<__Context__> for UseContext
where
    __Context__: HasSlotTypes,
    __Context__: CanCheckSlot,
{
    fn check_slot(
        __context__: &__Context__,
        slot: &<__Context__ as HasSlotTypes>::Slot,
    ) -> bool {
        <__Context__ as CanCheckSlot>::check_slot(__context__, slot)
    }
}
impl<__Context__> IsProviderFor<SlotCheckerComponent, __Context__, ()> for UseContext
where
    __Context__: HasSlotTypes,
    __Context__: CanCheckSlot,
{}
impl<__Context__, __Components__, __Path__> SlotChecker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasSlotTypes,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: SlotChecker<__Context__>,
{
    fn check_slot(
        __context__: &__Context__,
        slot: &<__Context__ as HasSlotTypes>::Slot,
    ) -> bool {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as SlotChecker<__Context__>>::check_slot(__context__, slot)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<SlotCheckerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasSlotTypes,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SlotCheckerComponent, __Context__, ()>
        + SlotChecker<__Context__>,
{}
impl<__Context__> SlotChecker<__Context__> for CheckInside
where
    __Context__: HasSlotTypes<Slot = Slot<__Context__>>,
{
    fn check_slot(
        __context__: &__Context__,
        slot: &<__Context__ as HasSlotTypes>::Slot,
    ) -> bool {
        #[allow(non_exhaustive_omitted_patterns)]
        match slot {
            Slot::Inside { .. } => true,
            _ => false,
        }
    }
}
impl<__Context__> IsProviderFor<SlotCheckerComponent, __Context__, ()> for CheckInside
where
    __Context__: HasSlotTypes<Slot = Slot<__Context__>>,
{}
///Provider `CheckInside` for [`SlotChecker`].
pub struct CheckInside;
fn main() {}
