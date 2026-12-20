#![feature(prelude_import)]
//! A `#[handle_log]` function that logs a field of its generic type without a `LogValue` bound.
//!
//! `show_value<T>` logs `value: &T`, so its definition requires `T: LogValue`, which nothing
//! bounds. rustc reports `E0277` at the definition. The tool keeps the error without rustc's
//! suggestion to write the bound after `#[cgp_fn]`. The fix bounds the parameter, as `T: LogValue`,
//! or as `T: Debug` with `?value`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `show_value` operation.
pub trait ShowValue<T> {
    ///The `show_value` operation.
    fn show_value(&self, value: &T);
}
impl<__Context__, T> ShowValue<T> for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn show_value(&self, value: &T) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                19u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["value"];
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
                        message: format_args!("showing"),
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
