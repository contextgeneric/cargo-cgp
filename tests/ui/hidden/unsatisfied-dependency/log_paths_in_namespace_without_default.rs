//! Logging wired by path on a context whose own namespace does not inherit `DefaultNamespace`.
//!
//! `App` joins `AppNamespace`, which declares no parent. `App` also wires `@cgp.core.log.logger`
//! and `@cgp.core.log.filter`, and no lookup reaches these entries. Calling `serve` fails, and the
//! tool reports the missing `LogFilterComponent` and `LoggerWithContextComponent`. A second
//! `namespace` line would fail, since a context joins one namespace. So the help says to make
//! `AppNamespace` inherit `DefaultNamespace`, and names the `cgp_namespace!` form.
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

cgp_namespace! { new AppNamespace { } }

pub struct App;
delegate_components! {
    App {
        namespace AppNamespace;
        @cgp.core.log.logger: PrintLog,
        @cgp.core.log.filter: EnableLog,
    }
}
fn main() {
    App.serve(8080);
}
