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

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E103 CGP-E104 CGP-E113

use cgp::core::log::{Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

#[cgp_impl(new PrintLog)]
impl<'a, Level> Logger<Level, LogEvent<'a>> {
    fn log(_level: Level, event: LogEvent<'a>) {
        println!("{}", event.message);
    }
}

#[cgp_impl(PrintLog)]
impl<'a, Level> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(&self, _level: Level, event: LogEvent<'a>) {
        println!("{}", event.message);
    }
}

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_info!(port = port; "serving");
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.logger: PrintLog,
    }
}

fn main() {
    App.serve(8080);
}
