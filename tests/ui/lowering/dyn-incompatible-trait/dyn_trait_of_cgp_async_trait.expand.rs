#![feature(prelude_import)]
//! A dyn type of a `#[derive_dyn]` component with an `async fn` under CGP's `#[async_trait]`.
//!
//! `#[async_trait]` below `#[cgp_component]` only allows a lint, so the trait that `#[derive_dyn]`
//! writes has an `async fn` too. Such a method is not dyn compatible, so the field's
//! `Box<dyn DynFetcher<App>>` fails with `E0038`. The attribute of the same name in the
//! `async-trait` crate boxes each future, and gives a dyn-compatible trait instead.
//!
//! `#[derive(HasField)]` names the field's type too, so rustc repeats the error there, and twice at
//! the field, once with a suggestion to write `Self`. The tool keeps one copy per place and drops
//! that suggestion, which does not apply.
//!
//! CGP error class: dyn-incompatible generated trait (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/dyn-incompatible-trait.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDyn;
use cgp::prelude::*;
#[allow(async_fn_in_trait)]
pub trait CanFetch {
    async fn fetch(&self, key: &str) -> String;
}
impl<__Context__> CanFetch for __Context__
where
    __Context__: Fetcher<__Context__>,
{
    async fn fetch(&self, key: &str) -> String {
        <__Context__ as Fetcher<__Context__>>::fetch(self, key).await
    }
}
///Provider trait for [`CanFetch`]. A provider imports this trait's component key, [`FetcherComponent`], beside it.
#[allow(async_fn_in_trait)]
pub trait Fetcher<__Context__>: IsProviderFor<FetcherComponent, __Context__, ()> {
    async fn fetch(__context__: &__Context__, key: &str) -> String;
}
impl<__Provider__, __Context__> Fetcher<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FetcherComponent>
        + IsProviderFor<FetcherComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FetcherComponent,
    >>::Delegate: Fetcher<__Context__>,
{
    async fn fetch(__context__: &__Context__, key: &str) -> String {
        <<__Provider__ as DelegateComponent<
            FetcherComponent,
        >>::Delegate as Fetcher<__Context__>>::fetch(__context__, key)
            .await
    }
}
///Component marker for [`CanFetch`].
pub struct FetcherComponent;
///Dyn-compatible trait for [`CanFetch`]. A context stores a value of it in a field and wires [`FetcherComponent`] to `UseDyn`.
#[allow(async_fn_in_trait)]
pub trait DynFetcher<__Context__> {
    async fn fetch(&self, __context__: &__Context__, key: &str) -> String;
}
impl<__Context__, __Provider__> DynFetcher<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Fetcher<__Context__>,
{
    async fn fetch(&self, __context__: &__Context__, key: &str) -> String {
        <__Provider__ as Fetcher<__Context__>>::fetch(__context__, key).await
    }
}
impl<__Context__> Fetcher<__Context__> for UseContext
where
    __Context__: CanFetch,
{
    async fn fetch(__context__: &__Context__, key: &str) -> String {
        <__Context__ as CanFetch>::fetch(__context__, key).await
    }
}
impl<__Context__> IsProviderFor<FetcherComponent, __Context__, ()> for UseContext
where
    __Context__: CanFetch,
{}
impl<__Context__, __Components__, __Path__> Fetcher<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Fetcher<__Context__>,
{
    async fn fetch(__context__: &__Context__, key: &str) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Fetcher<__Context__>>::fetch(__context__, key)
            .await
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FetcherComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FetcherComponent, __Context__, ()>
        + Fetcher<__Context__>,
{}
impl<__Context__, __Tag__, __Value__, __Dyn__> Fetcher<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynFetcher<__Context__>,
{
    async fn fetch(__context__: &__Context__, key: &str) -> String {
        <__Dyn__ as DynFetcher<
            __Context__,
        >>::fetch(
                ::core::ops::Deref::deref(
                    HasField::get_field(
                        __context__,
                        ::core::marker::PhantomData::<__Tag__>,
                    ),
                ),
                __context__,
                key,
            )
            .await
    }
}
impl<
    __Context__,
    __Tag__,
    __Value__,
    __Dyn__,
> IsProviderFor<FetcherComponent, __Context__, ()> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynFetcher<__Context__>,
{}
pub struct App {
    pub fetcher: Box<dyn DynFetcher<App>>,
}
impl HasField<Symbol!("fetcher")> for App {
    type Value = Box<dyn DynFetcher<App>>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("fetcher")>,
    ) -> &Self::Value {
        &self.fetcher
    }
}
impl HasFieldMut<Symbol!("fetcher")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("fetcher")>,
    ) -> &mut Self::Value {
        &mut self.fetcher
    }
}
impl DelegateComponent<FetcherComponent> for App {
    type Delegate = UseDyn<Symbol!("fetcher")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FetcherComponent, __Context__, __Params__> for App
where
    UseDyn<Symbol!("fetcher")>: IsProviderFor<FetcherComponent, __Context__, __Params__>,
{}
fn main() {}
