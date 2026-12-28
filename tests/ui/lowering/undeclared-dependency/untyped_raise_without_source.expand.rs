#![feature(prelude_import)]
//! An untyped `.raise_error()` in `#[handle_error]` bodies whose source type nothing lists.
//!
//! rustc reports `E0277`, the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not
//! satisfied, with its caret on the magic method's name in each host. The tool rewords each as
//! `[CGP-E081]`, which names the function or method that does not declare the source.
//! Without a turbofish, `.raise_error()` does not add a bound. Both methods have a receiver, so
//! their `CanRaiseErrorWithContext` for the inferred `ParseIntError` must come from the attribute's
//! list or another dependency, and neither the `#[cgp_fn]` function nor the `#[cgp_impl]` provider
//! declares it. The help names both fixes with the receiver's `ParseIntError`:
//! `#[handle_error(ParseIntError)]` or `.raise_error::<ParseIntError>()`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_level` operation.
pub trait ParseLevel: HasErrorType {
    ///The `parse_level` operation.
    fn parse_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseLevel for __Context__
where
    Self: HasErrorType,
{
    fn parse_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
        match text.parse::<u32>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
pub trait CanLoadLevel: HasErrorType {
    fn load_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanLoadLevel for __Context__
where
    __Context__: HasErrorType,
    __Context__: LevelLoader<__Context__>,
{
    fn load_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
        <__Context__ as LevelLoader<__Context__>>::load_level(self, text)
    }
}
///Provider trait for [`CanLoadLevel`]. A provider imports this trait's component key, [`LevelLoaderComponent`], beside it.
pub trait LevelLoader<__Context__>: IsProviderFor<LevelLoaderComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn load_level(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__> LevelLoader<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<LevelLoaderComponent>
        + IsProviderFor<LevelLoaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LevelLoaderComponent,
    >>::Delegate: LevelLoader<__Context__>,
{
    fn load_level(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            LevelLoaderComponent,
        >>::Delegate as LevelLoader<__Context__>>::load_level(__context__, text)
    }
}
///Component marker for [`CanLoadLevel`].
pub struct LevelLoaderComponent;
impl<__Context__> LevelLoader<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoadLevel,
{
    fn load_level(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanLoadLevel>::load_level(__context__, text)
    }
}
impl<__Context__> IsProviderFor<LevelLoaderComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanLoadLevel,
{}
impl<__Context__, __Components__, __Path__> LevelLoader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: LevelLoader<__Context__>,
{
    fn load_level(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as LevelLoader<__Context__>>::load_level(__context__, text)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LevelLoaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LevelLoaderComponent, __Context__, ()>
        + LevelLoader<__Context__>,
{}
impl<__Context__> LevelLoader<__Context__> for LoadLevel
where
    __Context__: HasErrorType,
{
    fn load_level(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
        match text.parse::<u32>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <__Context__ as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                        __error__,
                    ),
                )
            }
        }
    }
}
impl<__Context__> IsProviderFor<LevelLoaderComponent, __Context__, ()> for LoadLevel
where
    __Context__: HasErrorType,
{}
///Provider `LoadLevel` for [`LevelLoader`].
pub struct LoadLevel;
fn main() {}
