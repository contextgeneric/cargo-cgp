//! Log fields that are not `LogValue`s in a `#[cgp_impl]` provider, an `async` function, and a
//! `#[cgp_module]`.
//!
//! The tool words the first two as in a `#[cgp_fn]`. `Item` is the module's own type, which the
//! module's functions name as an associated type of the trait `Ports`. The help there bounds that
//! type in `#[uses]`, although `?item` compiles without the bound.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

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

#[async_trait]
#[cgp_fn]
#[handle_log]
pub async fn log_later(&self, user: &User) {
    log_info!(user = user; "later");
}

#[cgp_module]
#[handle_log]
pub mod ports {
    #[derive(Debug)]
    pub struct Item;

    pub fn log_item(&self, item: &Item) {
        log_info!(item = item; "item");
    }
}

fn main() {}
