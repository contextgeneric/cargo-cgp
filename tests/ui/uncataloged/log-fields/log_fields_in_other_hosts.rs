//! Log fields that are not `LogValue`s in a `#[cgp_impl]` provider, an `async` function, and a
//! `#[cgp_module]`.
//!
//! The tool words the first two as in a `#[cgp_fn]`, and `Item`, a type of the module, as any other
//! type. `Price` holds an abstract type, so the macro puts its struct into a hidden module. The
//! error names `Price` as an abstract type, and its help bounds that type in `#[uses]`, although a
//! bound of `Rate` by `Debug` is enough for `?price`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: local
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

#[cgp_type]
pub trait HasRateType {
    type Rate;
}

#[cgp_module]
#[handle_log]
#[use_type(HasRateType.Rate)]
pub mod ports {
    use super::HasRateType;

    #[derive(Debug)]
    pub struct Item;

    #[derive(Debug)]
    pub struct Price {
        pub rate: Rate,
    }

    pub fn log_item(&self, item: &Item) {
        log_info!(item = item; "item");
    }

    pub fn log_price(&self, price: &Price) {
        log_info!(price = price; "price");
    }
}

fn main() {}
