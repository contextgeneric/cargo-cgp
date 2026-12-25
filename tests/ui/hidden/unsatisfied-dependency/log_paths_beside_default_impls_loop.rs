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

//@quality: usability
//@codes: CGP-E003 CGP-E101 CGP-E104 CGP-E113

use cgp::core::component::DefaultImpls1;
use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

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
        for <Key, Value> in DefaultImpls1<GreeterComponent> {
            Key: Value,
        }
        @cgp.core.log.logger: PrintLog,
        @cgp.core.log.filter: EnableLog,
    }
}
fn main() {
    App.serve(8080);
}
