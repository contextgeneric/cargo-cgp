//! Log fields whose types stand for another type, by a bound of the function or by an impl.
//!
//! `log_pinned` fixes the abstract `User` to `Account`. The `[CGP-E083]` calls the type abstract
//! all the same, and its help bounds `User` by `LogValue`, which `Account` is not.
//! `log_item_of_abstract` and `log_item_beside_type` name a type through an associated type, and
//! keep rustc's errors. `log_copied` logs a copy of a parameter, which reads right.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct Account;

#[cgp_type]
pub trait HasUserType {
    type User;
}

pub trait HasItem {
    type Item;
}

impl<T> HasItem for Vec<T> {
    type Item = T;
}

#[cgp_fn]
#[handle_log]
#[use_type(HasUserType.{User = Account})]
pub fn log_pinned(&self, user: &User) {
    log_info!(user = user; "pinned");
}

#[cgp_fn]
#[handle_log]
#[use_type(HasUserType.User)]
pub fn log_item_of_abstract(&self, user: &<Vec<User> as HasItem>::Item) {
    log_info!(user = user; "abstract");
}

#[cgp_fn]
#[handle_log]
pub fn log_item_beside_type(&self, item: &<Vec<Account> as HasItem>::Item, account: &Account) {
    log_info!(item = item, account = account; "same type");
}

#[cgp_fn]
#[handle_log]
pub fn log_copied(&self, account: &Account) {
    let copied = account;
    log_info!(copied = copied; "copied");
}

fn main() {}
