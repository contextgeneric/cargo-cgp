#![feature(prelude_import)]
//! Plain code outside any CGP macro names types of a module without their context: a struct in a
//! literal, a variant in an expression and in a pattern, and a struct that nothing else ties to a
//! context. The alias `Amount<Context>` is a projection of its context, so the compiler cannot
//! infer the context, also where the signature names it. Each `[CGP-E074]` must name the type. The
//! `help` must write the context that the signature gives, as `Amount::<App>`, and leave a gap for
//! it in `three`, whose signature gives none.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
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
mod amount_types {
    use super::HasQuantityType;
    #[doc(hidden)]
    pub mod amount_types_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Amount<Quantity> {
            pub quantity: Quantity,
        }
        pub enum Balance<Quantity> {
            Held(Quantity),
            Empty,
        }
    }
    pub type Amount<Context> = amount_types_types::Amount<
        <Context as HasQuantityType>::Quantity,
    >;
    pub type Balance<Context> = amount_types_types::Balance<
        <Context as HasQuantityType>::Quantity,
    >;
    ///The trait for the `amount_types` module.
    pub trait HasAmountTypes: HasQuantityType {
        ///The `Amount` type.
        type Amount;
        ///The `Balance` type.
        type Balance;
    }
    impl<__Context__> HasAmountTypes for __Context__
    where
        Self: HasQuantityType,
    {
        ///The `Amount` type.
        type Amount = Amount<Self>;
        ///The `Balance` type.
        type Balance = Balance<Self>;
    }
}
pub use amount_types::*;
pub struct App;
impl DelegateComponent<QuantityTypeProviderComponent> for App {
    type Delegate = UseType<u64>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<QuantityTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<u64>: IsProviderFor<QuantityTypeProviderComponent, __Context__, __Params__>,
{}
pub fn double(amount: &Amount<App>) -> Amount<App> {
    let doubled = Amount {
        quantity: amount.quantity * 2,
    };
    doubled
}
pub fn hold(quantity: u64) -> Balance<App> {
    let balance = Balance::Held(quantity);
    balance
}
pub fn is_held(balance: &Balance<App>) -> bool {
    if let Balance::Held(_) = balance { true } else { false }
}
pub fn three() -> u64 {
    let amount = Amount { quantity: 3u64 };
    amount.quantity
}
fn main() {}
