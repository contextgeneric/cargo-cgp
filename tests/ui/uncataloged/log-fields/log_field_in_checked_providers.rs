//! Log fields that are not `LogValue`s in providers that contexts wire, check, and call, one of
//! them for a concrete context.
//!
//! The `[CGP-E083]` is the one error of each provider. The checks and the calls add none, since the
//! mistake is in the body and not in a bound. The key `guest` is not the name of its variable, so
//! that error has no help.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use cgp::core::log::{EnableLog, IgnoreLog, LogFilterComponent, LoggerWithContextComponent};
use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

#[cgp_component(UserLogger)]
pub trait CanLogUser {
    fn log_user(&self, user: &User);
}

#[cgp_impl(new LogUser)]
#[handle_log]
impl UserLogger {
    fn log_user(&self, user: &User) {
        log_info!(user = user; "user");
    }
}

#[cgp_impl(new LogUserOfMall)]
#[handle_log]
impl UserLogger for Mall {
    fn log_user(&self, user: &User) {
        log_info!(guest = user; "user");
    }
}

pub struct App;

pub struct Mall;

delegate_components! {
    App {
        LogFilterComponent: EnableLog,
        LoggerWithContextComponent: IgnoreLog,
        UserLoggerComponent: LogUser,
    }
}

delegate_components! {
    Mall {
        LogFilterComponent: EnableLog,
        LoggerWithContextComponent: IgnoreLog,
        UserLoggerComponent: LogUserOfMall,
    }
}

check_components! {
    App {
        UserLoggerComponent,
    }
}

check_components! {
    Mall {
        UserLoggerComponent,
    }
}

fn main() {
    App.log_user(&User);
    Mall.log_user(&User);
}
