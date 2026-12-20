#![feature(prelude_import)]
//! Log fields of two concrete types that are not `LogValue`s: one with both formatting traits, one
//! with neither.
//!
//! `Version` implements `Display` and derives `Debug`, so it can be logged as `%version` or
//! `?version`. `Token` implements neither, so no shorthand logs it. Each `log_info!` call fails
//! with rustc's `E0277`, which lists the trait's other implementors, and the tool passes both
//! through.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt;
use cgp::prelude::*;
pub struct Version {
    pub major: u32,
}
#[automatically_derived]
impl ::core::fmt::Debug for Version {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(
            f,
            "Version major",
            &&self.major,
        )
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("v{0}", self.major))
    }
}
pub struct Token {
    pub secret: u64,
}
///The trait for the `log_version` operation.
pub trait LogVersion {
    ///The `log_version` operation.
    fn log_version(&self, version: &Version);
}
impl<__Context__> LogVersion for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_version(&self, version: &Version) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                37u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["version"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(version);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("version"),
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
///The trait for the `log_token` operation.
pub trait LogToken {
    ///The `log_token` operation.
    fn log_token(&self, token: &Token);
}
impl<__Context__> LogToken for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_token(&self, token: &Token) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                43u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["token"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(token);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("token"),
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
