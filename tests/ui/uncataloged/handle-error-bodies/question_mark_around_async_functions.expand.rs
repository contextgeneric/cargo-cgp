#![feature(prelude_import)]
//! `?` on a foreign error in an `async` provider, and in a closure, an `async` block, and a
//! function with a concrete error.
//!
//! `#[cgp_impl]` keeps the body of `parse_port` in an `async` function. rustc's `E0277` stays on
//! every `?` here, also on that one, which `.raise_error()` would fix. A `?` in a closure or a
//! block returns from there.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanParsePort: HasErrorType {
    fn parse_port(
        &self,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <Self as HasErrorType>::Error>,
    >;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__>,
{
    fn parse_port(
        &self,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <Self as HasErrorType>::Error>,
    > {
        __Context__::parse_port(self, raw)
    }
}
///Provider trait for [`CanParsePort`]. A provider imports this trait's component key, [`PortParserComponent`], beside it.
pub trait PortParser<__Context__>: IsProviderFor<PortParserComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <__Context__ as HasErrorType>::Error>,
    >;
}
impl<__Provider__, __Context__> PortParser<__Context__> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<PortParserComponent>
        + IsProviderFor<PortParserComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        PortParserComponent,
    >>::Delegate: PortParser<__Context__>,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <__Context__ as HasErrorType>::Error>,
    > {
        <__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate::parse_port(__context__, raw)
    }
}
///Component marker for [`CanParsePort`].
pub struct PortParserComponent;
impl<__Context__> PortParser<__Context__> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanParsePort,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <__Context__ as HasErrorType>::Error>,
    > {
        __Context__::parse_port(__context__, raw)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanParsePort,
{}
impl<__Context__, __Components__, __Path__> PortParser<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: PortParser<__Context__>,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> impl ::core::future::Future<
        Output = Result<u16, <__Context__ as HasErrorType>::Error>,
    > {
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate::parse_port(__context__, raw)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PortParserComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PortParserComponent, __Context__, ()>
        + PortParser<__Context__>,
{}
impl<__Context__> PortParser<__Context__> for AskPort
where
    __Context__: HasErrorType,
{
    async fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        let parsed = async { raw.parse::<u16>() };
        Ok(parsed.await?)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for AskPort
where
    __Context__: HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
impl<__Context__> PortParser<__Context__> for AskAnyPort
where
    __Context__: CanRaiseErrorWithContext<core::num::ParseIntError>,
    __Context__: HasErrorType,
{
    async fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for AskAnyPort
where
    __Context__: CanRaiseErrorWithContext<core::num::ParseIntError>,
    __Context__: HasErrorType,
{}
///Provider `AskAnyPort` for [`PortParser`].
pub struct AskAnyPort;
///The trait for the `parse_in_block` operation.
pub trait ParseInBlock: HasErrorType {
    ///The `parse_in_block` operation.
    async fn parse_in_block(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseInBlock for __Context__
where
    Self: HasErrorType,
{
    async fn parse_in_block(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        async { Ok::<u16, <Self as HasErrorType>::Error>(raw.parse::<u16>()?) }.await
    }
}
///The trait for the `parse_in_closure` operation.
pub trait ParseInClosure: HasErrorType {
    ///The `parse_in_closure` operation.
    async fn parse_in_closure(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseInClosure for __Context__
where
    Self: HasErrorType,
{
    async fn parse_in_closure(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        let parse = |raw: &str| -> Result<u16, <Self as HasErrorType>::Error> {
            Ok(raw.parse::<u16>()?)
        };
        parse(raw)
    }
}
///The trait for the `parse_concrete` operation.
pub trait ParseConcrete {
    ///The `parse_concrete` operation.
    async fn parse_concrete(&self, raw: &str) -> Result<u16, String>;
}
impl<__Context__> ParseConcrete for __Context__ {
    async fn parse_concrete(&self, raw: &str) -> Result<u16, String> {
        Ok(raw.parse::<u16>()?)
    }
}
fn main() {}
