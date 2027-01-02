#![feature(prelude_import)]
//! A `#[cgp_module]` type with `#[bounds(Clone)]` and `#[derive(Clone)]` over an abstract type that
//! the context sets to a type without `Clone`, and `main` calls the module's builder. The module's
//! impl requires `Wallet<Self>: Clone`, which the derive meets only for a `Clone` currency, so the
//! call fails with `E0599`. The fix is a `Clone` currency, or dropping the bound.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
mod wallets {
    use super::HasCurrencyType;
    #[doc(hidden)]
    pub mod wallets_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Wallet<Currency> {
            pub currency: Currency,
        }
        #[automatically_derived]
        impl<Currency: ::core::clone::Clone> ::core::clone::Clone for Wallet<Currency> {
            #[inline]
            #[rustc_trivial_field_reads]
            fn clone(&self) -> Self {
                Wallet {
                    currency: ::core::clone::Clone::clone(&self.currency),
                }
            }
        }
    }
    pub type Wallet<Context> = wallets_types::Wallet<
        <Context as HasCurrencyType>::Currency,
    >;
    ///The trait for the `wallets` module.
    pub trait Wallets: HasCurrencyType {
        ///The `Wallet` type.
        type Wallet: Clone;
        ///The `wallet` operation.
        fn wallet(currency: <Self as HasCurrencyType>::Currency) -> Self::Wallet;
    }
    impl<__Context__> Wallets for __Context__
    where
        Self: HasCurrencyType,
        Wallet<Self>: Clone,
    {
        ///The `Wallet` type.
        type Wallet = Wallet<Self>;
        fn wallet(currency: <Self as HasCurrencyType>::Currency) -> Self::Wallet {
            wallets_types::Wallet { currency }
        }
    }
}
pub use wallets::*;
pub struct NotClone;
pub struct App;
impl DelegateComponent<CurrencyTypeProviderComponent> for App {
    type Delegate = UseType<NotClone>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CurrencyTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        NotClone,
    >: IsProviderFor<CurrencyTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {
    let _ = App::wallet(NotClone);
}
