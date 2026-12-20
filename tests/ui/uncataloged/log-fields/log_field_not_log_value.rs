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

//@quality: usability
//@codes: none

use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

#[derive(Debug)]
pub struct User {
    pub id: u32,
}

#[cgp_impl(new PrintLog)]
impl<'a, Level> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(&self, _level: Level, event: LogEvent<'a>) {
        println!("{}", event.message);
    }
}

#[cgp_fn]
#[handle_log]
pub fn greet_user(&self, user: &User) {
    log_info!(user = user; "greeting");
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
    App.greet_user(&User { id: 1 });
}
