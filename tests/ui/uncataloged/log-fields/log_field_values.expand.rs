#![feature(prelude_import)]
//! Log fields that are not `LogValue`s, from an implicit argument, a call, under another key,
//! behind references, at a level chosen at runtime, behind a dereference, and from a constant.
//!
//! The tool names each field by its key and its type without references. Its help writes the
//! shorthand over the key, as `?user`, which records a variable `user`. The value of `log_call` is
//! no variable, and that of `log_other_key` is a variable of another name, so neither has a help.
//! `log_deref` and `log_constant` have none either, although the shorthand records their values.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct User {
    pub id: Id,
}
#[automatically_derived]
impl ::core::fmt::Debug for User {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "User id", &&self.id)
    }
}
pub struct Id;
#[automatically_derived]
impl ::core::fmt::Debug for Id {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Id")
    }
}
fn make_user() -> User {
    User { id: Id }
}
///The trait for the `log_implicit` operation.
pub trait LogImplicit {
    ///The `log_implicit` operation.
    fn log_implicit(&self);
}
impl<__Context__> LogImplicit for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasField<Symbol!("user"), Value = User>,
{
    fn log_implicit(&self) {
        let user: &User = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("user")>,
        );
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                31u32,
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
                        message: format_args!("implicit"),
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
///The trait for the `log_call` operation.
pub trait LogCall {
    ///The `log_call` operation.
    fn log_call(&self);
}
impl<__Context__> LogCall for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_call(&self) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                37u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(make_user());
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("call"),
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
///The trait for the `log_other_key` operation.
pub trait LogOtherKey {
    ///The `log_other_key` operation.
    fn log_other_key(&self, user: &User);
}
impl<__Context__> LogOtherKey for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_other_key(&self, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                43u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["who", "type"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                let __cgp_log_value_1 = &(1_u32);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("key"),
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
///The trait for the `log_references` operation.
pub trait LogReferences {
    ///The `log_references` operation.
    fn log_references(&self, user: &&mut User);
}
impl<__Context__> LogReferences for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_references(&self, user: &&mut User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                49u32,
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
                        message: format_args!("references"),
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
///The trait for the `log_any` operation.
pub trait LogAny {
    ///The `log_any` operation.
    fn log_any(&self, level: cgp::core::log::AnyLogLevel, user: &User);
}
impl<__Context__> LogAny for __Context__
where
    Self: CanFilterLog<AnyLogLevel>
        + for<'__log> CanLogWithContext<AnyLogLevel, LogEvent<'__log>>,
{
    fn log_any(&self, level: cgp::core::log::AnyLogLevel, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                55u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            let __cgp_log_level: AnyLogLevel = level;
            if <Self as CanFilterLog<
                AnyLogLevel,
            >>::log_enabled(&__cgp_log_level, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <Self as CanLogWithContext<
                    AnyLogLevel,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    __cgp_log_level,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("any"),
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
///The trait for the `log_deref` operation.
pub trait LogDeref {
    ///The `log_deref` operation.
    fn log_deref(&self, user: &User);
}
impl<__Context__> LogDeref for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_deref(&self, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                61u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(*user);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("deref"),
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
const LIMIT: Id = Id;
///The trait for the `log_constant` operation.
pub trait LogConstant {
    ///The `log_constant` operation.
    fn log_constant(&self);
}
impl<__Context__> LogConstant for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_constant(&self) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                69u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["LIMIT"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(LIMIT);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("constant"),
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
