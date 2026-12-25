#![feature(prelude_import)]
//! The mistakes of `#[handle_error]` and `#[handle_log]` bodies, under a renamed import of
//! `#[cgp_fn]`.
//!
//! The tool knows the host of such a body by the macro's name in the source, which the import
//! changes. So it keeps rustc's four errors, which name the generated `__Context__` or a trait of
//! CGP's.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::cgp_fn as function;
pub struct User;
#[automatically_derived]
impl ::core::fmt::Debug for User {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "User")
    }
}
///The trait for the `question` operation.
pub trait Question: HasErrorType {
    ///The `question` operation.
    fn question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Question for __Context__
where
    Self: HasErrorType,
{
    fn question(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `raise` operation.
pub trait Raise: HasErrorType {
    ///The `raise` operation.
    fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Raise for __Context__
where
    Self: HasErrorType,
{
    fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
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
///The trait for the `wrap` operation.
pub trait Wrap: HasErrorType {
    ///The `wrap` operation.
    fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Wrap for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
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
                        FormattedArguments::new(format_args!("port")),
                    ),
                )
            }
        }
    }
}
///The trait for the `log_user` operation.
pub trait LogUser {
    ///The `log_user` operation.
    fn log_user(&self, user: &User);
}
impl<__Context__> LogUser for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_user(&self, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                40u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("user"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
fn main() {}
