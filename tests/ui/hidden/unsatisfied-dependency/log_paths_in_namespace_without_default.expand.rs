#![feature(prelude_import)]
//! Logging wired by path on a context whose own namespace does not inherit `DefaultNamespace`.
//!
//! `App` joins `AppNamespace`, which declares no parent. `App` also wires `@cgp.core.log.logger`
//! and `@cgp.core.log.filter`, and no lookup reaches these entries. Calling `serve` fails with the
//! output of a context that joins no namespace: the missing `LogFilterComponent` and
//! `LoggerWithContextComponent`. A second `namespace` line would fail, since a context joins one
//! namespace. The fix makes `AppNamespace` inherit `DefaultNamespace`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;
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
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: AppNamespace<App, Delegate = __Value__>,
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
    __Key__: AppNamespace<App, Delegate = __Value__>,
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
