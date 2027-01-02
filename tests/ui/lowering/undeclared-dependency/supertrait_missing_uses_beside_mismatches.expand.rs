#![feature(prelude_import)]
//! An `async` method and an associated type over a type of their component's requirement, which the
//! providers do not declare.
//!
//! Each `[CGP-E036]` names the import. rustc cannot compare the types without it, so it also gives
//! an `E0271` on the future of `load` and on the `Output` of `RunHere`. The tool does not know
//! these errors as consequences, since they do not say which type is not well-formed. They stay, on
//! the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
#[allow(async_fn_in_trait)]
pub trait CanLoad: HasErrorType {
    async fn load(&self) -> Result<u8, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoad for __Context__
where
    __Context__: HasErrorType,
    __Context__: Loader<__Context__>,
{
    async fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
        <__Context__ as Loader<__Context__>>::load(self).await
    }
}
///Provider trait for [`CanLoad`]. A provider imports this trait's component key, [`LoaderComponent`], beside it.
#[allow(async_fn_in_trait)]
pub trait Loader<__Context__>: IsProviderFor<LoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    async fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> Loader<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<LoaderComponent>
        + IsProviderFor<LoaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<LoaderComponent>>::Delegate: Loader<__Context__>,
{
    async fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LoaderComponent,
        >>::Delegate as Loader<__Context__>>::load(__context__)
            .await
    }
}
///Component marker for [`CanLoad`].
pub struct LoaderComponent;
impl<__Context__> Loader<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoad,
{
    async fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoad>::load(__context__).await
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
    async fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Loader<__Context__>>::load(__context__)
            .await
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
pub trait CanRun: HasErrorType {
    type Output;
    fn run(&self, last: <Self as HasErrorType>::Error) -> Self::Output;
}
impl<__Context__> CanRun for __Context__
where
    __Context__: HasErrorType,
    __Context__: Runner<__Context__>,
{
    type Output = <__Context__ as Runner<__Context__>>::Output;
    fn run(&self, last: <Self as HasErrorType>::Error) -> Self::Output {
        <__Context__ as Runner<__Context__>>::run(self, last)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    type Output;
    fn run(
        __context__: &__Context__,
        last: <__Context__ as HasErrorType>::Error,
    ) -> Self::Output;
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        RunnerComponent,
    >>::Delegate as Runner<__Context__>>::Output;
    fn run(
        __context__: &__Context__,
        last: <__Context__ as HasErrorType>::Error,
    ) -> Self::Output {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run(__context__, last)
    }
}
///Component marker for [`CanRun`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanRun,
{
    type Output = <__Context__ as CanRun>::Output;
    fn run(
        __context__: &__Context__,
        last: <__Context__ as HasErrorType>::Error,
    ) -> Self::Output {
        <__Context__ as CanRun>::run(__context__, last)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Runner<__Context__>>::Output;
    fn run(
        __context__: &__Context__,
        last: <__Context__ as HasErrorType>::Error,
    ) -> Self::Output {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::run(__context__, last)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RunnerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
impl<__Context__> Loader<__Context__> for LoadLater {
    async fn load(
        __context__: &__Context__,
    ) -> Result<u8, <__Context__ as HasErrorType>::Error> {
        Ok(1)
    }
}
impl<__Context__> IsProviderFor<LoaderComponent, __Context__, ()> for LoadLater {}
///Provider `LoadLater` for [`Loader`].
pub struct LoadLater;
impl<__Context__> Runner<__Context__> for RunHere {
    type Output = Vec<<__Context__ as HasErrorType>::Error>;
    fn run(
        __context__: &__Context__,
        last: <__Context__ as HasErrorType>::Error,
    ) -> Vec<<__Context__ as HasErrorType>::Error> {
        ::alloc::boxed::box_assume_init_into_vec_unsafe(
            ::alloc::intrinsics::write_box_via_move(
                ::alloc::boxed::Box::new_uninit(),
                [last],
            ),
        )
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunHere {}
///Provider `RunHere` for [`Runner`].
pub struct RunHere;
fn main() {}
