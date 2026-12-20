#![feature(prelude_import)]
//! A logger provider that implements only `Logger`, wired where a call with a receiver needs
//! `LoggerWithContext`.
//!
//! `serve` has a receiver, so `log_info!` needs `CanLogWithContext`, which `App` routes through
//! `@cgp.core.log.logger` to `PrintLog`. `PrintLog` implements only `Logger`, so the call fails,
//! and the tool reports "`PrintLog` is not a provider of `LoggerWithContext`" without naming
//! `LogWithoutContext`, which serves the logger with a context from the plain one. The fixture
//! imports the logger's key beside its provider trait, so it pins this mistake alone.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::{EnableLog, Logger, LoggerComponent};
use cgp::prelude::*;
impl<'a, __Context__, Level> Logger<__Context__, Level, LogEvent<'a>> for PrintLog {
    fn log(_level: Level, event: LogEvent<'a>) {
        {
            ::std::io::_print(format_args!("{0}\n", event.message));
        };
    }
}
impl<
    'a,
    __Context__,
    Level,
> IsProviderFor<LoggerComponent, __Context__, (Level, LogEvent<'a>)> for PrintLog {}
///Provider `PrintLog` for [`Logger`].
pub struct PrintLog;
///The trait for the `serve` operation.
pub trait Serve {
    ///The `serve` operation.
    fn serve(&self, port: u16);
}
impl<__Context__> Serve for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn serve(&self, port: u16) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                28u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["port"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(port);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("serving"),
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
    App.serve(8080);
}
