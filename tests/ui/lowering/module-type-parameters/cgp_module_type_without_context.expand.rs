#![feature(prelude_import)]
//! Plain code outside any CGP macro names types of a module without their context: a struct in a
//! literal, a variant in an expression and in a pattern, and a struct that nothing else ties to a
//! context. The alias `Amount<Context>` is a projection of its context, so the compiler cannot
//! infer the context, also where the signature names it. The messages must say that the context of
//! the module type cannot be inferred, and that it is written as `Amount::<App>` and
//! `Balance::<App>::Held`. Today, rustc's `E0284` speaks of a parameter `Context`, which the
//! program does not declare, and says nothing about its place.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
///Component marker for [`HasQuantityType`].
pub struct QuantityTypeProviderComponent;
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
impl<Quantity, __Context__> QuantityTypeProvider<__Context__> for UseType<Quantity> {
    type Quantity = Quantity;
}
impl<Quantity, __Context__> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for UseType<Quantity> {}
impl<__Provider__, Quantity, __Context__> QuantityTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        QuantityTypeProviderComponent,
        Type = Quantity,
    >,
{
    type Quantity = Quantity;
}
impl<
    __Provider__,
    Quantity,
    __Context__,
> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        QuantityTypeProviderComponent,
        Type = Quantity,
    >,
{}
mod amount_types {
    use super::HasQuantityType;
    #[doc(hidden)]
    pub struct __Amount<Quantity> {
        pub quantity: Quantity,
    }
    pub type Amount<Context> = __Amount<<Context as HasQuantityType>::Quantity>;
    #[doc(hidden)]
    pub enum __Balance<Quantity> {
        Held(Quantity),
        Empty,
    }
    pub type Balance<Context> = __Balance<<Context as HasQuantityType>::Quantity>;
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
