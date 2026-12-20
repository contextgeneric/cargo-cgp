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

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E115

use cgp::core::log::{EnableLog, Logger, LoggerComponent};
use cgp::prelude::*;

#[cgp_impl(new PrintLog)]
impl<'a, Level> Logger<Level, LogEvent<'a>> {
    fn log(_level: Level, event: LogEvent<'a>) {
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
        @cgp.core.log.filter: EnableLog,
    }
}
fn main() {
    App.serve(8080);
}
