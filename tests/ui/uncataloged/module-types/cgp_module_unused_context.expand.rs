#![feature(prelude_import)]
//! A `#[cgp_module]` type that names neither an abstract type nor `Self`, in a module with
//! `#[generics(T)]`. Every capturing type's alias takes the context, so `Boxed<Context, T>` fails
//! with `E0091` on its unused `Context`. The fix is a `PhantomData<Self>` field.
//!
//! CGP error class: none yet; a mistake in a `#[cgp_module]` type or an open import, outside the
//! catalog.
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
mod boxes {
    #[doc(hidden)]
    pub struct __Boxed<T> {
        pub item: T,
    }
    pub type Boxed<Context, T> = __Boxed<T>;
    ///The trait for the `boxes` module.
    pub trait Boxes<T> {
        ///The `Boxed` type.
        type Boxed;
    }
    impl<__Context__, T> Boxes<T> for __Context__ {
        ///The `Boxed` type.
        type Boxed = Boxed<Self, T>;
    }
}
pub use boxes::*;
fn main() {}
