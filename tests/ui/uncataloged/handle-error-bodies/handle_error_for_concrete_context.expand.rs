#![feature(prelude_import)]
//! An untyped `.raise_error()` and a `.wrap_error()` on a foreign error, in providers for a
//! concrete context.
//!
//! For a `?`, the tool asks that the function returns the abstract `Error` of a type parameter, so
//! `question_mark_in_providers_with_named_contexts` keeps rustc's error for `App`. It does not ask
//! so here. The `[CGP-E082]` therefore speaks of an abstract `Error`, which is a `String` in `App`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanParsePort: HasErrorType {
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__>,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__>>::parse_port(self, raw)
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error>;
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate as PortParser<__Context__>>::parse_port(__context__, raw)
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanParsePort>::parse_port(__context__, raw)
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as PortParser<__Context__>>::parse_port(__context__, raw)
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
pub struct App;
impl HasErrorType for App {
    type Error = String;
}
impl PortParser<App> for ParsePort
where
    App: HasErrorType,
{
    fn parse_port(
        __context__: &App,
        raw: &str,
    ) -> Result<u16, <App as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <App as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<App>::borrow(&__context__),
                        __error__,
                    ),
                )
            }
        }
    }
}
impl IsProviderFor<PortParserComponent, App, ()> for ParsePort
where
    App: HasErrorType,
{}
///Provider `ParsePort` for [`PortParser`].
pub struct ParsePort;
impl PortParser<App> for WrapPort
where
    App: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    App: HasErrorType,
{
    fn parse_port(
        __context__: &App,
        raw: &str,
    ) -> Result<u16, <App as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <App as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<App>::borrow(&__context__),
                        __error__,
                        FormattedArguments::new(format_args!("port")),
                    ),
                )
            }
        }
    }
}
impl IsProviderFor<PortParserComponent, App, ()> for WrapPort
where
    App: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    App: HasErrorType,
{}
///Provider `WrapPort` for [`PortParser`].
pub struct WrapPort;
fn main() {}
