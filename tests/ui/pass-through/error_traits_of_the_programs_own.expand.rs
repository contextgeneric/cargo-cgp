#![feature(prelude_import)]
//! Error traits of the program that have the names of CGP's, used as `#[handle_error]` would use
//! CGP's.
//!
//! The errors read as those of a mistake in a `#[handle_error]` body do. The tool knows CGP's
//! traits by the crate that defines them, so it keeps rustc's errors.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod own {
    use cgp::prelude::*;
    pub trait HasErrorType {
        type Error;
    }
    impl<__Context__> HasErrorType for __Context__
    where
        __Context__: ErrorTypeProvider<__Context__>,
    {
        type Error = <__Context__ as ErrorTypeProvider<__Context__>>::Error;
    }
    ///Provider trait for [`HasErrorType`]. A provider imports this trait's component key, [`ErrorTypeProviderComponent`], beside it.
    pub trait ErrorTypeProvider<
        __Context__,
    >: IsProviderFor<ErrorTypeProviderComponent, __Context__, ()> {
        type Error;
    }
    impl<__Provider__, __Context__> ErrorTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ErrorTypeProviderComponent>
            + IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ErrorTypeProviderComponent,
        >>::Delegate: ErrorTypeProvider<__Context__>,
    {
        type Error = <<__Provider__ as DelegateComponent<
            ErrorTypeProviderComponent,
        >>::Delegate as ErrorTypeProvider<__Context__>>::Error;
    }
    mod __has_error_type {
        ///Component marker for [`HasErrorType`](super::HasErrorType).
        pub struct ErrorTypeProviderComponent;
        ///The short name of the key of [`HasErrorType`](super::HasErrorType), for a `type` statement.
        pub mod error_type_provider {
            ///The short name of [`ErrorTypeProviderComponent`](super::ErrorTypeProviderComponent), for a `type` statement.
            pub type Error = super::ErrorTypeProviderComponent;
        }
    }
    pub use __has_error_type::ErrorTypeProviderComponent;
    pub use __has_error_type::error_type_provider;
    impl IsTypeComponent for error_type_provider::Error {}
    impl<__Context__> ErrorTypeProvider<__Context__> for UseContext
    where
        __Context__: HasErrorType,
    {
        type Error = <__Context__ as HasErrorType>::Error;
    }
    impl<__Context__> IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasErrorType,
    {}
    impl<__Context__, __Components__, __Path__> ErrorTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ErrorTypeProvider<__Context__>,
    {
        type Error = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ErrorTypeProvider<__Context__>>::Error;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
            + ErrorTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> ErrorTypeProvider<__Context__> for UseType<__Type__> {
        type Error = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> ErrorTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ErrorTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Error = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<ErrorTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ErrorTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait CanRaiseError<Source>: HasErrorType {
        fn raise_error(source: Source) -> Self::Error;
    }
    pub trait CanWrapError<Detail>: HasErrorType {
        fn wrap_error(error: Self::Error, detail: Detail) -> Self::Error;
    }
}
pub trait CanParsePort: own::HasErrorType {
    fn parse_port(&self, text: &str) -> Result<u16, <Self as own::HasErrorType>::Error>;
}
impl<__Context__> CanParsePort for __Context__
where
    __Context__: own::HasErrorType,
    __Context__: PortParser<__Context__>,
{
    fn parse_port(&self, text: &str) -> Result<u16, <Self as own::HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__>>::parse_port(self, text)
    }
}
///Provider trait for [`CanParsePort`]. A provider imports this trait's component key, [`PortParserComponent`], beside it.
pub trait PortParser<__Context__>: IsProviderFor<PortParserComponent, __Context__, ()>
where
    __Context__: own::HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u16, <__Context__ as own::HasErrorType>::Error>;
}
impl<__Provider__, __Context__> PortParser<__Context__> for __Provider__
where
    __Context__: own::HasErrorType,
    __Provider__: DelegateComponent<PortParserComponent>
        + IsProviderFor<PortParserComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        PortParserComponent,
    >>::Delegate: PortParser<__Context__>,
{
    fn parse_port(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u16, <__Context__ as own::HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate as PortParser<__Context__>>::parse_port(__context__, text)
    }
}
///Component marker for [`CanParsePort`].
pub struct PortParserComponent;
impl<__Context__> PortParser<__Context__> for UseContext
where
    __Context__: own::HasErrorType,
    __Context__: CanParsePort,
{
    fn parse_port(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u16, <__Context__ as own::HasErrorType>::Error> {
        <__Context__ as CanParsePort>::parse_port(__context__, text)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, ()> for UseContext
where
    __Context__: own::HasErrorType,
    __Context__: CanParsePort,
{}
impl<__Context__, __Components__, __Path__> PortParser<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: own::HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: PortParser<__Context__>,
{
    fn parse_port(
        __context__: &__Context__,
        text: &str,
    ) -> Result<u16, <__Context__ as own::HasErrorType>::Error> {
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
    __Context__: own::HasErrorType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PortParserComponent, __Context__, ()>
        + PortParser<__Context__>,
{}
impl<Context> PortParser<Context> for AskPort
where
    Context: own::HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        text: &str,
    ) -> Result<u16, <Context as own::HasErrorType>::Error> {
        Ok(text.parse::<u16>()?)
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for AskPort
where
    Context: own::HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
impl<Context> PortParser<Context> for RaisePort
where
    Context: own::HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        text: &str,
    ) -> Result<u16, <Context as own::HasErrorType>::Error> {
        match text.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Context as own::CanRaiseError<_>>::raise_error(error)),
        }
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for RaisePort
where
    Context: own::HasErrorType,
{}
///Provider `RaisePort` for [`PortParser`].
pub struct RaisePort;
impl<Context> PortParser<Context> for WrapPort
where
    Context: own::CanWrapError<&'static str>,
    Context: own::HasErrorType,
{
    fn parse_port(
        __context__: &Context,
        text: &str,
    ) -> Result<u16, <Context as own::HasErrorType>::Error> {
        match text.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => {
                Err(
                    <Context as own::CanWrapError<
                        &'static str,
                    >>::wrap_error(error, "port"),
                )
            }
        }
    }
}
impl<Context> IsProviderFor<PortParserComponent, Context, ()> for WrapPort
where
    Context: own::CanWrapError<&'static str>,
    Context: own::HasErrorType,
{}
///Provider `WrapPort` for [`PortParser`].
pub struct WrapPort;
fn main() {}
