#![feature(prelude_import)]
//! A type alias that the program writes itself, over the abstract type of a context, used without
//! its context. rustc gives the `E0284` that a type of a `#[cgp_module]` gets, but no module
//! declares `QuantityPair`, so the tool must leave the error as it is.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasQuantityType {
    type Quantity;
}
impl<__Context__> HasQuantityType for __Context__
where
    __Context__: QuantityTypeProvider<__Context__>,
{
    type Quantity = <__Context__ as QuantityTypeProvider<__Context__>>::Quantity;
}
///Provider trait for [`HasQuantityType`]. A provider imports this trait's component key, [`QuantityTypeProviderComponent`], beside it.
pub trait QuantityTypeProvider<
    __Context__,
>: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()> {
    type Quantity;
}
impl<__Provider__, __Context__> QuantityTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<QuantityTypeProviderComponent>
        + IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        QuantityTypeProviderComponent,
    >>::Delegate: QuantityTypeProvider<__Context__>,
{
    type Quantity = <<__Provider__ as DelegateComponent<
        QuantityTypeProviderComponent,
    >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
}
mod __has_quantity_type {
    ///Component marker for [`HasQuantityType`](super::HasQuantityType).
    pub struct QuantityTypeProviderComponent;
    ///The short name of the key of [`HasQuantityType`](super::HasQuantityType), for a `type` statement.
    pub mod quantity_type_provider {
        ///The short name of [`QuantityTypeProviderComponent`](super::QuantityTypeProviderComponent), for a `type` statement.
        pub type Quantity = super::QuantityTypeProviderComponent;
    }
}
pub use __has_quantity_type::QuantityTypeProviderComponent;
pub use __has_quantity_type::quantity_type_provider;
impl IsTypeComponent for quantity_type_provider::Quantity {}
impl<__Context__> QuantityTypeProvider<__Context__> for UseContext
where
    __Context__: HasQuantityType,
{
    type Quantity = <__Context__ as HasQuantityType>::Quantity;
}
impl<__Context__> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasQuantityType,
{}
impl<__Context__, __Components__, __Path__> QuantityTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: QuantityTypeProvider<__Context__>,
{
    type Quantity = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
        + QuantityTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> QuantityTypeProvider<__Context__> for UseType<__Type__> {
    type Quantity = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> QuantityTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        QuantityTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Quantity = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        QuantityTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub struct Pair<Item> {
    pub one: Item,
    pub other: Item,
}
pub type QuantityPair<Context> = Pair<<Context as HasQuantityType>::Quantity>;
pub fn sum() -> u64 {
    let pair = QuantityPair {
        one: 3u64,
        other: 4u64,
    };
    pair.one + pair.other
}
fn main() {}
