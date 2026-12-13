#![feature(prelude_import)]
//! A `#[cgp_module]` function reads an implicit `max` field that the context lacks, and `main`
//! calls it. The module's blanket impl requires `HasField` for every implicit argument, so the call
//! fails with the `E0599` "method exists but its trait bounds were not satisfied" form. The fix is
//! to give the context the field the module reads.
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
mod limits {
    use super::HasCurrencyType;
    ///The trait for the `limits` module.
    pub trait Limits: HasCurrencyType {
        ///The `limit` operation.
        fn limit(&self) -> u32;
    }
    impl<__Context__> Limits for __Context__
    where
        Self: HasField<Symbol!("max"), Value = u32>,
        Self: HasCurrencyType,
    {
        fn limit(&self) -> u32 {
            let max: u32 = ::core::clone::Clone::clone(
                HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("max")>),
            );
            max
        }
    }
}
pub use limits::*;
pub struct App;
impl DelegateComponent<CurrencyTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CurrencyTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        String,
    >: IsProviderFor<CurrencyTypeProviderComponent, __Context__, __Params__>,
{}
fn main() {
    let _ = App.limit();
}
