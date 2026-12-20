#![feature(prelude_import)]
//! A `#[handle_log]` function that logs a field whose concrete type is not a `LogValue`.
//!
//! `log_info!(user = user; …)` requires the value's type to implement `LogValue`, and `User`
//! derives only `Debug`. rustc reports `E0277`, "the trait bound `User: LogValue` is not
//! satisfied", with a list of the trait's other implementors, and the tool passes it through. The
//! fix logs the value through `Debug`, as `?user`. The fixture imports the logger's key beside its
//! provider trait, so it pins this mistake alone.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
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
impl<'a, __Context__, Level> LoggerWithContext<__Context__, Level, LogEvent<'a>>
for PrintLog {
    fn log_with_context(__context__: &__Context__, _level: Level, event: LogEvent<'a>) {
        {
            ::std::io::_print(format_args!("{0}\n", event.message));
        };
    }
}
impl<
    'a,
    __Context__,
    Level,
> IsProviderFor<LoggerWithContextComponent, __Context__, (Level, LogEvent<'a>)>
for PrintLog {}
///Provider `PrintLog` for [`LoggerWithContext`].
pub struct PrintLog;
///The trait for the `greet_user` operation.
pub trait GreetUser {
    ///The `greet_user` operation.
    fn greet_user(&self, user: &User);
}
impl<__Context__> GreetUser for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn greet_user(&self, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                33u32,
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
                        message: format_args!("greeting"),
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
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("log"), PathCons<Symbol!("logger"), __Wildcard__>>,
        >,
    >,
> for App {
    type Delegate = PrintLog;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("log"), PathCons<Symbol!("logger"), __Wildcard__>>,
        >,
    >,
    __Context__,
    __Params__,
> for App
where
    PrintLog: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<
                Symbol!("core"),
                PathCons<Symbol!("log"), PathCons<Symbol!("logger"), __Wildcard__>>,
            >,
        >,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("log"), PathCons<Symbol!("filter"), __Wildcard__>>,
        >,
    >,
> for App {
    type Delegate = EnableLog;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("log"), PathCons<Symbol!("filter"), __Wildcard__>>,
        >,
    >,
    __Context__,
    __Params__,
> for App
where
    EnableLog: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<
                Symbol!("core"),
                PathCons<Symbol!("log"), PathCons<Symbol!("filter"), __Wildcard__>>,
            >,
        >,
        __Context__,
        __Params__,
    >,
{}
fn main() {
    App.greet_user(&User { id: 1 });
}
