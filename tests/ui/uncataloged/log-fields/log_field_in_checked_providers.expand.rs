#![feature(prelude_import)]
//! Log fields that are not `LogValue`s in providers that contexts wire, check, and call, one of
//! them for a concrete context.
//!
//! The `[CGP-E083]` is the one error of each provider. The checks and the calls add none, since the
//! mistake is in the body and not in a bound. The key `guest` is not the name of its variable, so
//! that error has no help.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::{
    EnableLog, IgnoreLog, LogFilterComponent, LoggerWithContextComponent,
};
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
pub trait CanLogUser {
    fn log_user(&self, user: &User);
}
impl<__Context__> CanLogUser for __Context__
where
    __Context__: UserLogger<__Context__>,
{
    fn log_user(&self, user: &User) {
        <__Context__ as UserLogger<__Context__>>::log_user(self, user)
    }
}
///Provider trait for [`CanLogUser`]. A provider imports this trait's component key, [`UserLoggerComponent`], beside it.
pub trait UserLogger<__Context__>: IsProviderFor<UserLoggerComponent, __Context__, ()> {
    fn log_user(__context__: &__Context__, user: &User);
}
impl<__Provider__, __Context__> UserLogger<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UserLoggerComponent>
        + IsProviderFor<UserLoggerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UserLoggerComponent,
    >>::Delegate: UserLogger<__Context__>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <<__Provider__ as DelegateComponent<
            UserLoggerComponent,
        >>::Delegate as UserLogger<__Context__>>::log_user(__context__, user)
    }
}
///Component marker for [`CanLogUser`].
pub struct UserLoggerComponent;
impl<__Context__> UserLogger<__Context__> for UseContext
where
    __Context__: CanLogUser,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <__Context__ as CanLogUser>::log_user(__context__, user)
    }
}
impl<__Context__> IsProviderFor<UserLoggerComponent, __Context__, ()> for UseContext
where
    __Context__: CanLogUser,
{}
impl<__Context__, __Components__, __Path__> UserLogger<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: UserLogger<__Context__>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as UserLogger<__Context__>>::log_user(__context__, user)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UserLoggerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UserLoggerComponent, __Context__, ()>
        + UserLogger<__Context__>,
{}
impl<__Context__> UserLogger<__Context__> for LogUser
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                28u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <__Context__ as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <__Context__ as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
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
impl<__Context__> IsProviderFor<UserLoggerComponent, __Context__, ()> for LogUser
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{}
///Provider `LogUser` for [`UserLogger`].
pub struct LogUser;
impl UserLogger<Mall> for LogUserOfMall
where
    Mall: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_user(__context__: &Mall, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                36u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["guest"];
            if <Mall as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <Mall as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Mall>::borrow(&__context__),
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
impl IsProviderFor<UserLoggerComponent, Mall, ()> for LogUserOfMall
where
    Mall: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{}
///Provider `LogUserOfMall` for [`UserLogger`].
pub struct LogUserOfMall;
pub struct App;
pub struct Mall;
impl DelegateComponent<LogFilterComponent> for App {
    type Delegate = EnableLog;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LogFilterComponent, __Context__, __Params__> for App
where
    EnableLog: IsProviderFor<LogFilterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<LoggerWithContextComponent> for App {
    type Delegate = IgnoreLog;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LoggerWithContextComponent, __Context__, __Params__> for App
where
    IgnoreLog: IsProviderFor<LoggerWithContextComponent, __Context__, __Params__>,
{}
impl DelegateComponent<UserLoggerComponent> for App {
    type Delegate = LogUser;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<UserLoggerComponent, __Context__, __Params__> for App
where
    LogUser: IsProviderFor<UserLoggerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<LogFilterComponent> for Mall {
    type Delegate = EnableLog;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LogFilterComponent, __Context__, __Params__> for Mall
where
    EnableLog: IsProviderFor<LogFilterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<LoggerWithContextComponent> for Mall {
    type Delegate = IgnoreLog;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LoggerWithContextComponent, __Context__, __Params__> for Mall
where
    IgnoreLog: IsProviderFor<LoggerWithContextComponent, __Context__, __Params__>,
{}
impl DelegateComponent<UserLoggerComponent> for Mall {
    type Delegate = LogUserOfMall;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<UserLoggerComponent, __Context__, __Params__> for Mall
where
    LogUserOfMall: IsProviderFor<UserLoggerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<UserLoggerComponent, ()> for App {}
trait __CheckMall<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckMall<UserLoggerComponent, ()> for Mall {}
fn main() {
    App.log_user(&User);
    Mall.log_user(&User);
}
