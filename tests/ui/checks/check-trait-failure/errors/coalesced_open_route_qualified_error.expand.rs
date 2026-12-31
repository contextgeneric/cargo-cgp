#![feature(prelude_import)]
//! Two components whose providers raise the same unrouted `std::io::Error`, in a crate with its own
//! `Error`.
//!
//! `LoadFile` and `SaveFile` each raise a `std::io::Error`, and `App`'s open `ErrorRaiserComponent`
//! table has no entry for it. The two failed checks share that cause, so the tool reports them as
//! one block. Its headline, its note, and its `help` keep the qualifier of `std::io::Error`, which
//! tells the type apart from the crate's own `backend::Error`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::DebugError;
use cgp::prelude::*;
pub mod backend {
    pub struct Error(pub String);
    #[automatically_derived]
    impl ::core::fmt::Debug for Error {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(f, "Error", &&self.0)
        }
    }
}
pub trait CanLoad: HasErrorType {
    fn load(&self) -> Result<String, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: HasErrorType,
    __Context__: Loader<__Context__>,
{
    fn load(&self) -> Result<String, <Self as HasErrorType>::Error> {
        <__Context__ as Loader<__Context__>>::load(self)
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<String, <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Loader<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<LoaderComponent>>::Delegate: Loader<__Context__>,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__)
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__> Loader<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoad,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoad>::load(__context__)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoad,
{}
impl<__Context__, __Components__, __Path__> Loader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Loader<__Context__>,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LoaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LoaderComponent, __Context__, ()> + Loader<__Context__>,
{}
pub trait CanSave: HasErrorType {
    fn save(&self) -> Result<(), <Self as HasErrorType>::Error>;
}
impl<__Context__> CanSave for __Context__
where
    __Context__: HasErrorType,
    __Context__: Saver<__Context__>,
{
    fn save(&self) -> Result<(), <Self as HasErrorType>::Error> {
        <__Context__ as Saver<__Context__>>::save(self)
    }
}
///Provider trait for [`CanSave`]. A provider imports this trait's component key, [`SaverComponent`], beside it.
pub trait Saver<__Context__>: IsProviderFor<SaverComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn save(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Saver<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<SaverComponent>
        + IsProviderFor<SaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<SaverComponent>>::Delegate: Saver<__Context__>,
{
    fn save(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            SaverComponent,
        >>::Delegate as Saver<__Context__>>::save(__context__)
    }
}
///Component marker for [`CanSave`].
pub struct SaverComponent;
impl<__Context__> Saver<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanSave,
{
    fn save(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanSave>::save(__context__)
    }
}
impl<__Context__> IsProviderFor<SaverComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanSave,
{}
impl<__Context__, __Components__, __Path__> Saver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Saver<__Context__>,
{
    fn save(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Saver<__Context__>>::save(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<SaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SaverComponent, __Context__, ()> + Saver<__Context__>,
{}
impl<__Context__> Loader<__Context__> for LoadFile
where
    __Context__: CanRaiseError<std::io::Error>,
    __Context__: HasErrorType,
{
    fn load(
        __context__: &__Context__,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        Err(__Context__::raise_error(std::io::Error::other("no file")))
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadFile
where
    __Context__: CanRaiseError<std::io::Error>,
    __Context__: HasErrorType,
{}
///Provider `LoadFile` for [`Loader`].
pub struct LoadFile;
impl<__Context__> Saver<__Context__> for SaveFile
where
    __Context__: CanRaiseError<std::io::Error>,
    __Context__: HasErrorType,
{
    fn save(
        __context__: &__Context__,
    ) -> Result<(), <__Context__ as HasErrorType>::Error> {
        Err(__Context__::raise_error(std::io::Error::other("no space")))
    }
}
impl<__Context__> IsProviderFor<SaverComponent, __Context__, ()> for SaveFile
where
    __Context__: CanRaiseError<std::io::Error>,
    __Context__: HasErrorType,
{}
///Provider `SaveFile` for [`Saver`].
pub struct SaveFile;
pub struct App;
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ErrorRaiserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ErrorRaiserComponent),
    >: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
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
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>>
for App {
    type Delegate = DebugError;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    DebugError: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<LoaderComponent> for App {
    type Delegate = LoadFile;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LoaderComponent, __Context__, __Params__> for App
where
    LoadFile: IsProviderFor<LoaderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SaverComponent> for App {
    type Delegate = SaveFile;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SaverComponent, __Context__, __Params__> for App
where
    SaveFile: IsProviderFor<SaverComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<LoaderComponent, ()> for App {}
impl __CheckApp<SaverComponent, ()> for App {}
pub fn unused(_error: backend::Error) {}
fn main() {}
