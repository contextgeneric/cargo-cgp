#![feature(prelude_import)]
//! A `?` that one macro writes in a constant and in a method of one provider.
//!
//! The two stand at one place, and the constant's comes first. Its own error, that a constant takes
//! no `?`, is plain Rust. The method's `?` is on a foreign error, which gets a `[CGP-E080]` where
//! it stands alone.
//!
//! The first `?` at the place decides, so rustc's error on the method's stays too, on the generated
//! `__Context__`. The tool drops only the help that writes a bound for `__Context__`.
//!
//! CGP error class: none yet; a `?` on a foreign error.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
macro_rules! port {
    ($raw:expr) => {
        $raw .parse::< u16 > () ?
    };
}
pub trait CanParsePort: HasErrorType {
    const PORT: Result<u16, ParseIntError>;
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__>,
{
    const PORT: Result<u16, ParseIntError> = <__Context__ as PortParser<
        __Context__,
    >>::PORT;
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        __Context__::parse_port(self, raw)
    }
}
///Provider trait for [`CanParsePort`]. A provider imports this trait's component key, [`PortParserComponent`], beside it.
pub trait PortParser<__Context__>: IsProviderFor<PortParserComponent, __Context__, ()>
where
    __Context__: HasErrorType,
{
    const PORT: Result<u16, ParseIntError>;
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
    const PORT: Result<u16, ParseIntError> = <<__Provider__ as DelegateComponent<
        PortParserComponent,
    >>::Delegate as PortParser<__Context__>>::PORT;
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
    const PORT: Result<u16, ParseIntError> = <__Context__ as CanParsePort>::PORT;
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
    const PORT: Result<u16, ParseIntError> = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as PortParser<__Context__>>::PORT;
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
impl<__Context__> PortParser<__Context__> for AskPort
where
    __Context__: HasErrorType,
{
    const PORT: Result<u16, ParseIntError> = Ok("80".parse::<u16>()?);
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for AskPort
where
    __Context__: HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
fn main() {}
