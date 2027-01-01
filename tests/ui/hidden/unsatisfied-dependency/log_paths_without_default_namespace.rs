//! Logging wired by path on a context that does not join `DefaultNamespace`.
//!
//! `App` wires `@cgp.core.log.logger` and `@cgp.core.log.filter`, the paths that the logging
//! components register in `DefaultNamespace`. `App` does not join that namespace, so no lookup
//! reaches the entries. Calling `serve` fails, and the tool reports the missing
//! `LogFilterComponent` and `LoggerWithContextComponent`. The wiring holds entries under both
//! components' registered paths. The one help therefore says to add `namespace DefaultNamespace;`,
//! and none says to wire the components, since those entries would conflict with the namespace.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E104 CGP-E113

use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

#[cgp_impl(new PrintLog)]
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
        @cgp.core.log.logger: PrintLog,
        @cgp.core.log.filter: EnableLog,
    }
}
fn main() {
    App.serve(8080);
}
