#![feature(prelude_import)]
//! A `#[handle_log]` function called on a context that wires a logger but no filter.
//!
//! The tool recovers the missing filter entry that rustc's `E0599` hides, as
//! ``[CGP-E003] missing wiring for `@cgp.core.log.filter.LogFilterComponent.LevelInfo` on `App` ``.
//! `log_info!` makes `serve` require `CanFilterLog<LevelInfo>` beside
//! `for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>`, and `App` joins `DefaultNamespace`
//! and wires `@cgp.core.log.logger` without `@cgp.core.log.filter`. Calling the method fails with
//! rustc's "the method exists but its trait bounds were not satisfied", whose note names the
//! `RedirectLookup` bound. The call-site anchor walks `App: Serve` through the filter's redirect to
//! the missing per-level entry.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::{
    Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent,
};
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
                37u32,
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
fn main() {
    App.serve(8080);
}
