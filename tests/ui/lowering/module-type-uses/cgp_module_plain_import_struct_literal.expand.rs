#![feature(prelude_import)]
//! A `#[cgp_fn]` builds a `#[cgp_module]` struct under a plain `#[use_type]` import. A plain import
//! keeps the type opaque, an associated type of the module's trait, so the struct literal is no
//! value of it, and rustc's `E0308` finds the struct behind it. `[CGP-E073]` must say that
//! `Amount` is not open there, and the `help` must open it, which pins the type to the module's
//! struct.
//!
//! CGP error class: module type use (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-uses.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasCurrencyType {
    type Currency;
}
impl<__Context__> HasCurrencyType for __Context__
where
    __Context__: CurrencyTypeProvider<__Context__>,
{
    type Currency = <__Context__ as CurrencyTypeProvider<__Context__>>::Currency;
}
///Provider trait for [`HasCurrencyType`]. A provider imports this trait's component key, [`CurrencyTypeProviderComponent`], beside it.
pub trait CurrencyTypeProvider<
    __Context__,
>: IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()> {
    type Currency;
}
impl<__Provider__, __Context__> CurrencyTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CurrencyTypeProviderComponent>
        + IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CurrencyTypeProviderComponent,
    >>::Delegate: CurrencyTypeProvider<__Context__>,
{
    type Currency = <<__Provider__ as DelegateComponent<
        CurrencyTypeProviderComponent,
    >>::Delegate as CurrencyTypeProvider<__Context__>>::Currency;
}
mod __has_currency_type {
    ///Component marker for [`HasCurrencyType`](super::HasCurrencyType).
    pub struct CurrencyTypeProviderComponent;
    ///The short name of the key of [`HasCurrencyType`](super::HasCurrencyType), for a `type` statement.
    pub mod currency_type_provider {
        ///The short name of [`CurrencyTypeProviderComponent`](super::CurrencyTypeProviderComponent), for a `type` statement.
        pub type Currency = super::CurrencyTypeProviderComponent;
    }
}
pub use __has_currency_type::CurrencyTypeProviderComponent;
pub use __has_currency_type::currency_type_provider;
impl IsTypeComponent for currency_type_provider::Currency {}
impl<__Context__> CurrencyTypeProvider<__Context__> for UseContext
where
    __Context__: HasCurrencyType,
{
    type Currency = <__Context__ as HasCurrencyType>::Currency;
}
impl<__Context__> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasCurrencyType,
{}
impl<__Context__, __Components__, __Path__> CurrencyTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: CurrencyTypeProvider<__Context__>,
{
    type Currency = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as CurrencyTypeProvider<__Context__>>::Currency;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
        + CurrencyTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> CurrencyTypeProvider<__Context__> for UseType<__Type__> {
    type Currency = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> CurrencyTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CurrencyTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Currency = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CurrencyTypeProviderComponent,
        Type = __Type__,
    >,
{}
mod amounts {
    use super::HasCurrencyType;
    #[doc(hidden)]
    pub mod amounts_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Amount<Currency> {
            pub currency: Currency,
            pub cents: u64,
        }
    }
    pub type Amount<Context> = amounts_types::Amount<
        <Context as HasCurrencyType>::Currency,
    >;
    ///The trait for the `amounts` module.
    pub trait Amounts: HasCurrencyType {
        ///The `Amount` type.
        type Amount;
    }
    impl<__Context__> Amounts for __Context__
    where
        Self: HasCurrencyType,
    {
        ///The `Amount` type.
        type Amount = Amount<Self>;
    }
}
pub use amounts::*;
///The trait for the `zero` operation.
pub trait Zero: Amounts + HasCurrencyType {
    ///The `zero` operation.
    fn zero(
        &self,
        currency: <Self as HasCurrencyType>::Currency,
    ) -> <Self as Amounts>::Amount;
}
impl<__Context__> Zero for __Context__
where
    Self: Amounts,
    Self: HasCurrencyType,
{
    fn zero(
        &self,
        currency: <Self as HasCurrencyType>::Currency,
    ) -> <Self as Amounts>::Amount {
        Amount { currency, cents: 0 }
    }
}
fn main() {}
