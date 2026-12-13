#![feature(prelude_import)]
//! A `#[cgp_module]` with `#[generics(T)]` whose type leaves `T` unused. Every type of a generic
//! module takes every module generic, so the hidden item `__Tag<Currency, T>` fails with `E0392`.
//! The fix is a `PhantomData<T>` field, or a module of its own for the type.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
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
///Component marker for [`HasCurrencyType`].
pub struct CurrencyTypeProviderComponent;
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
impl<Currency, __Context__> CurrencyTypeProvider<__Context__> for UseType<Currency> {
    type Currency = Currency;
}
impl<Currency, __Context__> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for UseType<Currency> {}
impl<__Provider__, Currency, __Context__> CurrencyTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CurrencyTypeProviderComponent,
        Type = Currency,
    >,
{
    type Currency = Currency;
}
impl<
    __Provider__,
    Currency,
    __Context__,
> IsProviderFor<CurrencyTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CurrencyTypeProviderComponent,
        Type = Currency,
    >,
{}
mod tags {
    use super::HasCurrencyType;
    #[doc(hidden)]
    pub struct __Tag<Currency, T> {
        pub currency: Currency,
    }
    pub type Tag<Context, T> = __Tag<<Context as HasCurrencyType>::Currency, T>;
    ///The trait for the `tags` module.
    pub trait Tags<T>: HasCurrencyType {
        ///The `Tag` type.
        type Tag;
    }
    impl<__Context__, T> Tags<T> for __Context__
    where
        Self: HasCurrencyType,
    {
        ///The `Tag` type.
        type Tag = Tag<Self, T>;
    }
}
pub use tags::*;
fn main() {}
