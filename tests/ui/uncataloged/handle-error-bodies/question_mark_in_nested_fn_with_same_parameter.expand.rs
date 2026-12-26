#![feature(prelude_import)]
//! `?` on a foreign error in a provider over `Context`, and in a function nested in it whose own
//! parameter has that name.
//!
//! `#[handle_error]` does not rewrite the nested function, whose `Context` is another parameter.
//! The tool words both `?`s as `[CGP-E080]`, so the help for the nested one names a magic method
//! that does not exist there.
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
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
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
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
impl<Context> PortParser<Context> for AskPort
where
    Context: HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        raw: &str,
    ) -> Result<u16, <Context as HasErrorType>::Error> {
        fn parse<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
            Ok(raw.parse::<u16>()?)
        }
        parse::<Context>("80")?;
        Ok(raw.parse::<u16>()?)
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for AskPort
where
    Context: HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
fn main() {}
