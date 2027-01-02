#![feature(prelude_import)]
//! `?` on foreign errors whose source a supertrait, an associated type, or a `where` clause
//! declares, and magic calls on the error of a type parameter's `FromStr`.
//!
//! The tool looks for the source among the bounds that the function states itself. It finds the one
//! in the `where` clause of `declared_by_where_clause`. It does not look through the supertrait of
//! `CanReportPort`, and it does not resolve `<u16 as FromStr>::Err`. The help for those two names
//! the type, which compiles too.
//!
//! The error of `raw.parse::<T>()` is no type that the tool reads, so the `?` and the
//! `.wrap_error()` on it keep rustc's error, and the help for `.raise_error()` writes `E`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use core::str::FromStr;
use cgp::prelude::*;
pub trait CanReportPort: CanRaiseErrorWithContext<ParseIntError> {
    fn report_port(&self);
}
impl<__Context__> CanReportPort for __Context__
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Context__: PortReporter<__Context__>,
{
    fn report_port(&self) {
        <__Context__ as PortReporter<__Context__>>::report_port(self)
    }
}
///Provider trait for [`CanReportPort`]. A provider imports this trait's component key, [`PortReporterComponent`], beside it.
pub trait PortReporter<
    __Context__,
>: IsProviderFor<PortReporterComponent, __Context__, ()>
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
{
    fn report_port(__context__: &__Context__);
}
impl<__Provider__, __Context__> PortReporter<__Context__> for __Provider__
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Provider__: DelegateComponent<PortReporterComponent>
        + IsProviderFor<PortReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        PortReporterComponent,
    >>::Delegate: PortReporter<__Context__>,
{
    fn report_port(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            PortReporterComponent,
        >>::Delegate as PortReporter<__Context__>>::report_port(__context__)
    }
}
///Component marker for [`CanReportPort`].
pub struct PortReporterComponent;
impl<__Context__> PortReporter<__Context__> for UseContext
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Context__: CanReportPort,
{
    fn report_port(__context__: &__Context__) {
        <__Context__ as CanReportPort>::report_port(__context__)
    }
}
impl<__Context__> IsProviderFor<PortReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Context__: CanReportPort,
{}
impl<__Context__, __Components__, __Path__> PortReporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: PortReporter<__Context__>,
{
    fn report_port(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as PortReporter<__Context__>>::report_port(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PortReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: CanRaiseErrorWithContext<ParseIntError>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<PortReporterComponent, __Context__, ()>
        + PortReporter<__Context__>,
{}
///The trait for the `declared_by_supertrait` operation.
pub trait DeclaredBySupertrait: HasErrorType {
    ///The `declared_by_supertrait` operation.
    fn declared_by_supertrait(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> DeclaredBySupertrait for __Context__
where
    Self: CanReportPort,
    Self: HasErrorType,
{
    fn declared_by_supertrait(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `declared_by_associated_type` operation.
pub trait DeclaredByAssociatedType: HasErrorType {
    ///The `declared_by_associated_type` operation.
    fn declared_by_associated_type(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> DeclaredByAssociatedType for __Context__
where
    Self: CanRaiseErrorWithContext<<u16 as FromStr>::Err>,
    Self: HasErrorType,
{
    fn declared_by_associated_type(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `declared_by_where_clause` operation.
pub trait DeclaredByWhereClause: HasErrorType {
    ///The `declared_by_where_clause` operation.
    fn declared_by_where_clause(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> DeclaredByWhereClause for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>,
    Self: HasErrorType,
{
    fn declared_by_where_clause(
        &self,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `parse_any` operation.
pub trait ParseAny<T: FromStr>: HasErrorType {
    ///The `parse_any` operation.
    fn parse_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error>;
}
impl<__Context__, T: FromStr> ParseAny<T> for __Context__
where
    Self: HasErrorType,
{
    fn parse_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<T>()?)
    }
}
///The trait for the `raise_any` operation.
pub trait RaiseAny<T: FromStr>: HasErrorType {
    ///The `raise_any` operation.
    fn raise_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error>;
}
impl<__Context__, T: FromStr> RaiseAny<T> for __Context__
where
    Self: HasErrorType,
{
    fn raise_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error> {
        match raw.parse::<T>() {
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
///The trait for the `wrap_any` operation.
pub trait WrapAny<T: FromStr>: HasErrorType {
    ///The `wrap_any` operation.
    fn wrap_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error>;
}
impl<__Context__, T: FromStr> WrapAny<T> for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap_any(&self, raw: &str) -> Result<T, <Self as HasErrorType>::Error> {
        match raw.parse::<T>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                        FormattedArguments::new(format_args!("any")),
                    ),
                )
            }
        }
    }
}
fn main() {}
