#![feature(prelude_import)]
//! A `#[cgp_fn]` passes on two fields of the types `Tagged<u8>` and `Tagged<u32>` in one value, and
//! opens neither. `[CGP-E073]` must name both. `#[use_type]` takes each name once, so the `help`
//! must rename the second import, as `open Tagged<u32> as Tagged2`.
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
mod tags {
    use super::HasUnitType;
    #[doc(hidden)]
    pub mod tags_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Tagged<Unit, Value> {
            pub unit: Unit,
            pub value: Value,
        }
        pub struct Row<Unit> {
            pub small: tags_types::Tagged<Unit, u8>,
            pub large: tags_types::Tagged<Unit, u32>,
        }
    }
    pub type Tagged<Context, Value> = tags_types::Tagged<
        <Context as HasUnitType>::Unit,
        Value,
    >;
    pub type Row<Context> = tags_types::Row<<Context as HasUnitType>::Unit>;
    ///The trait for the `tags` module.
    pub trait Tags: HasUnitType {
        ///The `Tagged` type.
        type Tagged<Value>;
        ///The `Row` type.
        type Row;
    }
    impl<__Context__> Tags for __Context__
    where
        Self: HasUnitType,
    {
        ///The `Tagged` type.
        type Tagged<Value> = Tagged<Self, Value>;
        ///The `Row` type.
        type Row = Row<Self>;
    }
}
pub use tags::*;
pub struct Pair<First, Second> {
    pub first: First,
    pub second: Second,
}
pub trait CanTakePair: Tags + Sized {
    fn take_pair(
        &self,
        pair: Pair<<Self as Tags>::Tagged<u8>, <Self as Tags>::Tagged<u32>>,
    );
}
///The trait for the `take_row` operation.
pub trait TakeRow: Tags {
    ///The `take_row` operation.
    fn take_row(&self, row: <Self as Tags>::Row);
}
impl<__Context__> TakeRow for __Context__
where
    Self: CanTakePair,
    Self: Tags<Row = Row<Self>>,
{
    fn take_row(&self, row: <Self as Tags>::Row) {
        let pair = Pair {
            first: row.small,
            second: row.large,
        };
        self.take_pair(pair)
    }
}
fn main() {}
