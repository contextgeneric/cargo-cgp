#![feature(prelude_import)]
//! An open import of a `#[cgp_module]` type that mentions no abstract type. Such a type stays as
//! written, without an alias over the context, so the open import's pin passes the context to a
//! struct that takes no parameters (`E0107`). The fix is a plain import, since the type is already
//! concrete.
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
mod markers {
    pub struct Marker {
        pub id: u8,
    }
    ///The trait for the `markers` module.
    pub trait Markers {
        ///The `Marker` type.
        type Marker;
    }
    impl<__Context__> Markers for __Context__ {
        ///The `Marker` type.
        type Marker = Marker;
    }
}
pub use markers::*;
///The trait for the `new_marker` operation.
pub trait NewMarker: Markers {
    ///The `new_marker` operation.
    fn new_marker(&self) -> <Self as Markers>::Marker;
}
impl<__Context__> NewMarker for __Context__
where
    Self: Markers<Marker = Marker<Self>>,
{
    fn new_marker(&self) -> <Self as Markers>::Marker {
        Marker::<Self> { id: 1 }
    }
}
fn main() {}
