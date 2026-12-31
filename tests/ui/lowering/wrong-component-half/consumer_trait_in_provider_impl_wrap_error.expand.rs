#![feature(prelude_import)]
//! A `#[cgp_impl]` header naming the consumer trait, over a body with a wrong `.wrap_error()`.
//!
//! The header makes the macro write an inside-out impl. rustc also rejects the body's
//! `.wrap_error()` with an `E0308`, whose note names the generated `__Context__`. The tool counts
//! that error among the consequences of the header, so `[CGP-E032]` stands alone. The body has a
//! mistake of its own, since `raw.parse::<u16>()` holds a `ParseIntError`. It shows as `[CGP-E082]`
//! once the header is fixed.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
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
impl<__Context__> CanParsePort<__Context__> for ParseDecimalPort
where
    __Context__: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <__Context__ as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                        __error__,
                        FormattedArguments::new(format_args!("parsing {0}", raw)),
                    ),
                )
            }
        }
    }
}
impl<__Context__> IsProviderFor<CanParsePortComponent, __Context__, ()>
for ParseDecimalPort
where
    __Context__: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{}
///Provider `ParseDecimalPort` for [`CanParsePort`].
pub struct ParseDecimalPort;
fn main() {}
