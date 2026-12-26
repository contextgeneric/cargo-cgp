#![feature(prelude_import)]
//! Log calls that a repetition of a macro writes at one place, and calls of one macro that is used
//! twice.
//!
//! `log_each!` writes three functions whose log calls share their place, and two of them log a
//! wrong field. The tool counts the two fields as those of one call, and keeps rustc's errors. Each
//! use of `log_one!` writes one call, whose field gets a `[CGP-E083]`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct User;
#[automatically_derived]
impl ::core::fmt::Debug for User {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "User")
    }
}
pub struct Shop;
#[automatically_derived]
impl ::core::fmt::Debug for Shop {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Shop")
    }
}
macro_rules! log_each {
    ($($name:ident : $key:ident, $ty:ty;)*) => {
        $(#[cgp_fn] #[handle_log] pub fn $name (& self, id : u32, value : &$ty) {
        log_info!(id = id, $key = value; "each"); })*
    };
}
///The trait for the `log_port` operation.
pub trait LogPort {
    ///The `log_port` operation.
    fn log_port(&self, id: u32, value: &u16);
}
impl<__Context__> LogPort for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_port(&self, id: u32, value: &u16) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                34u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["id", "port"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(id);
                let __cgp_log_value_1 = &(value);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("each"),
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
///The trait for the `log_user` operation.
pub trait LogUser {
    ///The `log_user` operation.
    fn log_user(&self, id: u32, value: &User);
}
impl<__Context__> LogUser for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_user(&self, id: u32, value: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                34u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["id", "user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(id);
                let __cgp_log_value_1 = &(value);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("each"),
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
///The trait for the `log_shop` operation.
pub trait LogShop {
    ///The `log_shop` operation.
    fn log_shop(&self, id: u32, value: &Shop);
}
impl<__Context__> LogShop for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_shop(&self, id: u32, value: &Shop) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                34u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["id", "shop"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(id);
                let __cgp_log_value_1 = &(value);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("each"),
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
macro_rules! log_one {
    ($name:ident, $key:ident, $ty:ty) => {
        #[cgp_fn] #[handle_log] pub fn $name (& self, value : &$ty) { log_info!($key =
        value; "one"); }
    };
}
///The trait for the `log_seller` operation.
pub trait LogSeller {
    ///The `log_seller` operation.
    fn log_seller(&self, value: &User);
}
impl<__Context__> LogSeller for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_seller(&self, value: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                50u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["seller"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(value);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("one"),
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
///The trait for the `log_branch` operation.
pub trait LogBranch {
    ///The `log_branch` operation.
    fn log_branch(&self, value: &Shop);
}
impl<__Context__> LogBranch for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_branch(&self, value: &Shop) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                51u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["branch"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(value);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("one"),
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
