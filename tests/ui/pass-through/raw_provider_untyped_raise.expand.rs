#![feature(prelude_import)]
//! A `#[cgp_new_provider]` body that raises an error through `CanRaiseError<_>` by hand.
//!
//! `ParsePortDirectly` is a raw provider impl, so `#[handle_error]` cannot apply to it. Its body
//! calls `<Context as CanRaiseError<_>>::raise_error`, which fixes no source type. The impl does
//! not bound the context by that trait. rustc reports `E0277` on the unmet `CanRaiseError<_>`
//! bound, and the tool keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
impl<Context> PortParser<Context> for ParsePortDirectly
where
    Context: HasErrorType,
{
    fn parse_port(_context: &Context, text: &str) -> Result<u16, Context::Error> {
        match text.trim().parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Context as CanRaiseError<_>>::raise_error(error)),
        }
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for ParsePortDirectly
where
    Context: HasErrorType,
{}
///Provider `ParsePortDirectly` for [`PortParser`].
pub struct ParsePortDirectly;
fn main() {}
