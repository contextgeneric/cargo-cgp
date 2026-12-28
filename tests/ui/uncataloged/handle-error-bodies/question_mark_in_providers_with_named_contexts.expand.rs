#![feature(prelude_import)]
//! Mistakes in providers that name their context, one a type parameter and the other a concrete
//! type.
//!
//! The tool words the mistakes over the parameter `Context` as `[CGP-E080]` and `[CGP-E081]`. The
//! error of the concrete `App` is a `String`, so the `?` in its provider is plain Rust, and keeps
//! rustc's `E0277`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;
pub trait CanParsePort: HasErrorType {
    fn parse_port(&self, text: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__>,
{
    fn parse_port(&self, text: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__>>::parse_port(self, text)
    }
}
///Provider trait for [`CanParsePort`]. A provider imports this trait's component key, [`PortParserComponent`], beside it.
pub trait PortParser<__Context__>: IsProviderFor<PortParserComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        text: &str,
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
        text: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate as PortParser<__Context__>>::parse_port(__context__, text)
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
        text: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanParsePort>::parse_port(__context__, text)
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
        text: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as PortParser<__Context__>>::parse_port(__context__, text)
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
impl<Context> PortParser<Context> for ParsePort
where
    Context: HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        text: &str,
    ) -> Result<u16, <Context as HasErrorType>::Error> {
        Ok(text.parse::<u16>()?)
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for ParsePort
where
    Context: HasErrorType,
{}
///Provider `ParsePort` for [`PortParser`].
pub struct ParsePort;
impl<Context> PortParser<Context> for RaisePort
where
    Context: HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        text: &str,
    ) -> Result<u16, <Context as HasErrorType>::Error> {
        match text.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Context as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Context>::borrow(&__context__),
                        __error__,
                    ),
                )
            }
        }
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for RaisePort
where
    Context: HasErrorType,
{}
///Provider `RaisePort` for [`PortParser`].
pub struct RaisePort;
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
impl DelegateComponent<PortParserComponent> for App {
    type Delegate = ParsePortForApp;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PortParserComponent, __Context__, __Params__> for App
where
    ParsePortForApp: IsProviderFor<PortParserComponent, __Context__, __Params__>,
{}
impl PortParser<App> for ParsePortForApp
where
    App: HasErrorType,
{
    fn parse_port(
        __context__: &App,
        text: &str,
    ) -> Result<u16, <App as HasErrorType>::Error> {
        Ok(text.parse::<u16>()?)
    }
}
impl IsProviderFor<PortParserComponent, App, ()> for ParsePortForApp
where
    App: HasErrorType,
{}
///Provider `ParsePortForApp` for [`PortParser`].
pub struct ParsePortForApp;
fn main() {}
