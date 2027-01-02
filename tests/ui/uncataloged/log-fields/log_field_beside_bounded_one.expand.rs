#![feature(prelude_import)]
//! A log call with two fields, of which the function's own bound makes one a `LogValue`.
//!
//! `show_pair` bounds `T: LogValue`, so `value` can be logged, and `User` derives only `Debug`.
//! Both fields share the call's caret. rustc reports `E0277` for `User` alone. The tool rewords it
//! as `[CGP-E083]`, which names `user`, with the help to log it through `Debug`, as `?user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::LogValue;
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
///The trait for the `show_pair` operation.
pub trait ShowPair<T: LogValue> {
    ///The `show_pair` operation.
    fn show_pair(&self, value: &T, user: &User);
}
impl<__Context__, T: LogValue> ShowPair<T> for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn show_pair(&self, value: &T, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                23u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["value", "user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(value);
                let __cgp_log_value_1 = &(user);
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
