#![feature(prelude_import)]
//! A log field that is not a `LogValue`, logged inside a closure in a `#[handle_log]` body.
//!
//! `log_users` logs each `User` inside a closure that takes it as a parameter. rustc reports
//! `E0277`, "the trait bound `User: LogValue` is not satisfied in `User`". The tool rewords it as
//! `[CGP-E083]`, which names the field `user` and its type, with the help to log it as `?user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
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
///The trait for the `log_users` operation.
pub trait LogUsers {
    ///The `log_users` operation.
    fn log_users(&self, users: Vec<User>);
}
impl<__Context__> LogUsers for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_users(&self, users: Vec<User>) {
        users
            .into_iter()
            .for_each(|user: User| {
                {
                    static __CGP_LOG_SITE: LogSite = LogSite::new(
                        "ui",
                        "ui",
                        "src/main.rs",
                        23u32,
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
            });
    }
}
fn main() {}
