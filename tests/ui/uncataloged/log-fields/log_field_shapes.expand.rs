#![feature(prelude_import)]
//! Log fields that are not `LogValue`s, from a local binding and two in one call.
//!
//! `log_local` logs a `User` that a `let` binds, and rustc's `E0277` reads "the trait bound `User:
//! LogValue` is not satisfied in `User`". `log_pair` logs two `User`s in one `log_info!` call, and
//! the two fields share the call's caret and rustc's message, so rustc reports one `E0277` for
//! both. The tool rewords the local's error as `[CGP-E083]`, with the help to log it as `?user`. It
//! keeps rustc's error for the pair, whose one error stands for two fields.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct User {
    pub id: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for User {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "User id", &&self.id)
    }
}
///The trait for the `log_local` operation.
pub trait LogLocal {
    ///The `log_local` operation.
    fn log_local(&self, id: u32);
}
impl<__Context__> LogLocal for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_local(&self, id: u32) {
        let user = User { id };
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                26u32,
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
                        message: format_args!("local"),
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
///The trait for the `log_pair` operation.
pub trait LogPair {
    ///The `log_pair` operation.
    fn log_pair(&self, first: &User, second: &User);
}
impl<__Context__> LogPair for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_pair(&self, first: &User, second: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                32u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["first", "second"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(first);
                let __cgp_log_value_1 = &(second);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("pair"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                __cgp_log_value_0 as &dyn LogValue,
                                __cgp_log_value_1 as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
fn main() {}
