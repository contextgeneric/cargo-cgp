#![feature(prelude_import)]
//! One error type without an error kind that a provider raises in two contexts.
//!
//! `LoadThrough` raises its error on the context and on `Backend`, and both wire the raiser
//! `RaiseByKind`, which needs the error's kind. `ConfigError` has none. That is one mistake, and
//! the tree shows each of the two ways to it. The output counts two root causes, and states the
//! same sentence for each.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::base::traits::ErrorImplKind;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
impl<__Context__, E: ErrorImplKind> ErrorRaiser<__Context__, E> for RaiseByKind
where
    __Context__: HasErrorType<Error = String>,
{
    fn raise_error(_error: E) -> String {
        String::new()
    }
}
impl<__Context__, E: ErrorImplKind> IsProviderFor<ErrorRaiserComponent, __Context__, (E)>
for RaiseByKind
where
    __Context__: HasErrorType<Error = String>,
{}
///Provider `RaiseByKind` for [`ErrorRaiser`].
pub struct RaiseByKind;
pub trait CanLoad<E> {
    fn load(&self, error: E);
}
impl<__Context__, E> CanLoad<E> for __Context__
where
    __Context__: Loader<__Context__, E>,
{
    fn load(&self, error: E) {
        <__Context__ as Loader<__Context__, E>>::load(self, error)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__, E>: IsProviderFor<LoaderComponent, __Context__, (E)> {
    fn load(__context__: &__Context__, error: E);
}
impl<__Provider__, __Context__, E> Loader<__Context__, E> for __Provider__
where
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, (E)>,
    <__Provider__ as DelegateComponent<
        LoaderComponent,
    >>::Delegate: Loader<__Context__, E>,
{
    fn load(__context__: &__Context__, error: E) {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__, E>>::load(__context__, error)
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__, E> Loader<__Context__, E> for UseContext
where
    __Context__: CanLoad<E>,
{
    fn load(__context__: &__Context__, error: E) {
        <__Context__ as CanLoad<E>>::load(__context__, error)
    }
}
impl<__Context__, E> IsProviderFor<LoaderComponent, __Context__, (E)> for UseContext
where
    __Context__: CanLoad<E>,
{}
impl<__Context__, E, __Components__, __Path__> Loader<__Context__, E>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@E)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@E)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@E)>>::Output,
    >>::Delegate: Loader<__Context__, E>,
{
    fn load(__context__: &__Context__, error: E) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@E)>>::Output,
        >>::Delegate as Loader<__Context__, E>>::load(__context__, error)
    }
}
impl<
    __Context__,
    E,
    __Components__,
    __Path__,
> IsProviderFor<LoaderComponent, __Context__, (E)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@E)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@E)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@E)>>::Output,
    >>::Delegate: IsProviderFor<LoaderComponent, __Context__, (E)>
        + Loader<__Context__, E>,
{}
impl<__Context__, E> Loader<__Context__, E> for LoadThrough
where
    Backend: CanRaiseError<E>,
    __Context__: CanRaiseError<E>,
{
    fn load(__context__: &__Context__, _error: E) {}
}
impl<__Context__, E> IsProviderFor<LoaderComponent, __Context__, (E)> for LoadThrough
where
    Backend: CanRaiseError<E>,
    __Context__: CanRaiseError<E>,
{}
///Provider `LoadThrough` for [`Loader`].
pub struct LoadThrough;
pub struct ConfigError {
    pub line: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for ConfigError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(
            f,
            "ConfigError line",
            &&self.line,
        )
    }
}
pub struct Backend;
impl DelegateComponent<ErrorTypeProviderComponent> for Backend {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for Backend
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserComponent> for Backend {
    type Delegate = RaiseByKind;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for Backend
where
    RaiseByKind: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
pub struct App;
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RaiseByKind;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RaiseByKind: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
impl DelegateComponent<LoaderComponent> for App {
    type Delegate = LoadThrough;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LoaderComponent, __Context__, __Params__> for App
where
    LoadThrough: IsProviderFor<LoaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<LoaderComponent, ConfigError> for App {}
fn main() {}
