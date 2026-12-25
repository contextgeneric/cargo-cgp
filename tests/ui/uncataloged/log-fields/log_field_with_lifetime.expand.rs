#![feature(prelude_import)]
//! Log fields whose type has a lifetime that is not the function's own: one of a local value, one
//! of a trait object, and one of a function pointer.
//!
//! The tool words each as `[CGP-E083]`, with the help to log it through `Debug`, which every one of
//! these types implements.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Debug;
use cgp::prelude::*;
pub struct Name<'a>(pub &'a str);
#[automatically_derived]
impl<'a> ::core::fmt::Debug for Name<'a> {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "Name", &&self.0)
    }
}
///The trait for the `log_borrowed` operation.
pub trait LogBorrowed {
    ///The `log_borrowed` operation.
    fn log_borrowed(&self, raw: &str);
}
impl<__Context__> LogBorrowed for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_borrowed(&self, raw: &str) {
        let name = Name(raw);
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                23u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["name"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(name);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("borrowed"),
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
///The trait for the `log_boxed` operation.
pub trait LogBoxed {
    ///The `log_boxed` operation.
    fn log_boxed(&self, shown: &Box<dyn Debug>);
}
impl<__Context__> LogBoxed for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_boxed(&self, shown: &Box<dyn Debug>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                29u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["shown"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(shown);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("boxed"),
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
///The trait for the `log_static` operation.
pub trait LogStatic {
    ///The `log_static` operation.
    fn log_static(&self, shown: &(dyn Debug + 'static));
}
impl<__Context__> LogStatic for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_static(&self, shown: &(dyn Debug + 'static)) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                35u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["shown"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(shown);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("static"),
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
///The trait for the `log_pointer` operation.
pub trait LogPointer {
    ///The `log_pointer` operation.
    fn log_pointer(&self, run: fn(&str) -> u8);
}
impl<__Context__> LogPointer for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_pointer(&self, run: fn(&str) -> u8) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                41u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["run"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(run);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("pointer"),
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
