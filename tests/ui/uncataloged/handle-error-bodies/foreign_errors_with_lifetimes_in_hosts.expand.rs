#![feature(prelude_import)]
//! Errors that borrow from an argument, in functions with and without a receiver, in providers, and
//! in a module, and two errors that borrow nothing.
//!
//! Each help declares the borrowed type for every lifetime, by the trait with a context for a
//! function with a receiver and by the plain one otherwise. The tool does not tell a `&'static str`
//! from another `&str`, and the bound over every lifetime holds for both. The type of `ask_boxed`
//! is named at the call.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::error::Error as StdError;
use cgp::prelude::*;
pub struct Misread<'a, 'b>(pub &'a str, pub &'b str);
pub fn read<'a, 'b>(raw: &'a str, name: &'b str) -> Result<u16, Misread<'a, 'b>> {
    Err(Misread(raw, name))
}
pub fn echo(raw: &str) -> Result<u16, &str> {
    Err(raw)
}
pub fn fixed(_raw: &str) -> Result<u16, &'static str> {
    Err("fixed")
}
pub fn boxed(_raw: &str) -> Result<u16, Box<dyn StdError>> {
    Err("boxed".into())
}
pub trait CanParsePort: HasErrorType {
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__>,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__>>::parse_port(self, raw)
    }
    fn parse_plain(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__>>::parse_plain(raw)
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
    fn parse_plain(raw: &str) -> Result<u16, <__Context__ as HasErrorType>::Error>;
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
    fn parse_plain(raw: &str) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate as PortParser<__Context__>>::parse_plain(raw)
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
    fn parse_plain(raw: &str) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanParsePort>::parse_plain(raw)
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
    fn parse_plain(raw: &str) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as PortParser<__Context__>>::parse_plain(raw)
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
    __Context__: for<'__message> CanWrapError<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        Ok(read(raw, "port")?)
    }
    fn parse_plain(raw: &str) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        match echo(raw) {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <__Context__ as CanWrapError<
                        _,
                    >>::wrap_error(
                        __error__,
                        FormattedArguments::new(format_args!("plain")),
                    ),
                )
            }
        }
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for AskPort
where
    __Context__: for<'__message> CanWrapError<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
mod ports {
    use super::echo;
    ///The trait for the `ports` module.
    pub trait Ports: HasErrorType {
        ///The `ask_in_module` operation.
        fn ask_in_module(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
        ///The `raise_in_module` operation.
        fn raise_in_module(raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
    }
    impl<__Context__> Ports for __Context__
    where
        Self: HasErrorType,
    {
        fn ask_in_module(
            &self,
            raw: &str,
        ) -> Result<u16, <Self as HasErrorType>::Error> {
            Ok(echo(raw)?)
        }
        fn raise_in_module(raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
            match echo(raw) {
                ::core::result::Result::Ok(__value__) => {
                    ::core::result::Result::Ok(__value__)
                }
                ::core::result::Result::Err(__error__) => {
                    ::core::result::Result::Err(
                        <Self as CanRaiseError<_>>::raise_error(__error__),
                    )
                }
            }
        }
    }
}
pub use ports::*;
///The trait for the `ask_static` operation.
pub trait AskStatic: HasErrorType {
    ///The `ask_static` operation.
    fn ask_static(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> AskStatic for __Context__
where
    Self: HasErrorType,
{
    fn ask_static(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(fixed(raw)?)
    }
}
///The trait for the `ask_boxed` operation.
pub trait AskBoxed: HasErrorType {
    ///The `ask_boxed` operation.
    fn ask_boxed(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> AskBoxed for __Context__
where
    Self: HasErrorType,
{
    fn ask_boxed(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(boxed(raw)?)
    }
}
fn main() {}
