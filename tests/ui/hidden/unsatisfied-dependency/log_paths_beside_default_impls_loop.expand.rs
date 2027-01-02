#![feature(prelude_import)]
//! Logging wired by path beside a bare-key `for` loop over `DefaultImpls1<GreeterComponent>`.
//!
//! `App` joins no namespace, so no lookup reaches its `@cgp.core.log` entries. The loop writes a
//! blanket `DelegateComponent` entry over every key, bounded by `DefaultImpls1`, which is no
//! namespace join. A join beside it would overlap that entry, so no help names the namespace.
//! Calling `serve` fails, and the tool reports the missing `LogFilterComponent` and
//! `LoggerWithContextComponent`, with a help to wire them.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::DefaultImpls1;
use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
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
                34u32,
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
impl<Key, Value> DelegateComponent<Key> for App
where
    Key: DefaultImpls1<GreeterComponent, App, Delegate = Value>,
{
    type Delegate = Value;
}
impl<
    Key,
    Value,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<Key, __Context__, __Params__> for App
where
    Key: DefaultImpls1<GreeterComponent, App, Delegate = Value>,
    Value: IsProviderFor<Key, __Context__, __Params__>,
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
