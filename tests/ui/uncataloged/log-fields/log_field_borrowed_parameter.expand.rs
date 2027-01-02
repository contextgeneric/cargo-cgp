#![feature(prelude_import)]
//! Log fields that are parameters with a lifetime of the function inside their type: an `Option`, a
//! slice, a `Vec`, a struct, and a trait object that leave it out, and an `Option` whose lifetime
//! the method declares.
//!
//! The tool words each as `[CGP-E083]`, with the lifetime left out of the type or written as `'_`,
//! and with the help to log it through `Debug`. In `log_beside`, the field that can be logged holds
//! such a lifetime too, and only the other one is named, without a help. The program compiles with
//! the `?` of each help, and without the field `user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::{Arguments, Debug};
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
pub struct User;
///The trait for the `log_option` operation.
pub trait LogOption {
    ///The `log_option` operation.
    fn log_option(&self, nick: Option<&str>);
}
impl<__Context__> LogOption for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_option(&self, nick: Option<&str>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                27u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["nick"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(nick);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("option"),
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
///The trait for the `log_slice` operation.
pub trait LogSlice {
    ///The `log_slice` operation.
    fn log_slice(&self, names: &[&str]);
}
impl<__Context__> LogSlice for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_slice(&self, names: &[&str]) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                33u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["names"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(names);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("slice"),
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
///The trait for the `log_vec` operation.
pub trait LogVec {
    ///The `log_vec` operation.
    fn log_vec(&self, names: Vec<&str>);
}
impl<__Context__> LogVec for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_vec(&self, names: Vec<&str>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                39u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["names"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(names);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("vec"),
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
///The trait for the `log_struct` operation.
pub trait LogStruct {
    ///The `log_struct` operation.
    fn log_struct(&self, name: Name<'_>);
}
impl<__Context__> LogStruct for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_struct(&self, name: Name<'_>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                45u32,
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
                        message: format_args!("struct"),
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
///The trait for the `log_object` operation.
pub trait LogObject {
    ///The `log_object` operation.
    fn log_object(&self, shown: &dyn Debug);
}
impl<__Context__> LogObject for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_object(&self, shown: &dyn Debug) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                51u32,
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
                        message: format_args!("object"),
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
///The trait for the `log_beside` operation.
pub trait LogBeside {
    ///The `log_beside` operation.
    fn log_beside(&self, text: Arguments<'_>, user: &User);
}
impl<__Context__> LogBeside for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_beside(&self, text: Arguments<'_>, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                57u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["text", "user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(text);
                let __cgp_log_value_1 = &(user);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("beside"),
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
pub trait CanRecord {
    fn record<'a>(&self, nick: Option<&'a str>) -> Option<&'a str>;
}
impl<__Context__> CanRecord for __Context__
where
    __Context__: Recorder<__Context__>,
{
    fn record<'a>(&self, nick: Option<&'a str>) -> Option<&'a str> {
        <__Context__ as Recorder<__Context__>>::record(self, nick)
    }
}
///Provider trait for [`CanRecord`]. A provider imports this trait's component key, [`RecorderComponent`], beside it.
pub trait Recorder<__Context__>: IsProviderFor<RecorderComponent, __Context__, ()> {
    fn record<'a>(__context__: &__Context__, nick: Option<&'a str>) -> Option<&'a str>;
}
impl<__Provider__, __Context__> Recorder<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RecorderComponent>
        + IsProviderFor<RecorderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        RecorderComponent,
    >>::Delegate: Recorder<__Context__>,
{
    fn record<'a>(__context__: &__Context__, nick: Option<&'a str>) -> Option<&'a str> {
        <<__Provider__ as DelegateComponent<
            RecorderComponent,
        >>::Delegate as Recorder<__Context__>>::record(__context__, nick)
    }
}
///Component marker for [`CanRecord`].
pub struct RecorderComponent;
impl<__Context__> Recorder<__Context__> for UseContext
where
    __Context__: CanRecord,
{
    fn record<'a>(__context__: &__Context__, nick: Option<&'a str>) -> Option<&'a str> {
        <__Context__ as CanRecord>::record(__context__, nick)
    }
}
impl<__Context__> IsProviderFor<RecorderComponent, __Context__, ()> for UseContext
where
    __Context__: CanRecord,
{}
impl<__Context__, __Components__, __Path__> Recorder<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Recorder<__Context__>,
{
    fn record<'a>(__context__: &__Context__, nick: Option<&'a str>) -> Option<&'a str> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Recorder<__Context__>>::record(__context__, nick)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RecorderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RecorderComponent, __Context__, ()>
        + Recorder<__Context__>,
{}
impl<__Context__> Recorder<__Context__> for LogNick
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn record<'a>(__context__: &__Context__, nick: Option<&'a str>) -> Option<&'a str> {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                69u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["nick"];
            if <__Context__ as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(nick);
                <__Context__ as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("declared"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
        nick
    }
}
impl<__Context__> IsProviderFor<RecorderComponent, __Context__, ()> for LogNick
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{}
///Provider `LogNick` for [`Recorder`].
pub struct LogNick;
fn main() {}
