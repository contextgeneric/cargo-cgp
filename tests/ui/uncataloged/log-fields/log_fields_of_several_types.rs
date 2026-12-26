//! Log calls with several fields that are not `LogValue`s, of one type and of several.
//!
//! rustc reports each type once at the call's one caret, whichever fields have it. The tool keeps
//! its errors for a call with two such fields. The message has to name the fields of the type that
//! the error is about, as `seller` and `buyer`, and the two types named `User` have to stay apart.
//! In `log_in_shorthand` only `shop` fails, and its error is worded already.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use cgp::prelude::*;

#[derive(Debug)]
pub struct User;

#[derive(Debug)]
pub struct Shop;

pub mod archive {
    #[derive(Debug)]
    pub struct User;
}

#[derive(Debug)]
pub struct Name<'a>(pub &'a str);

#[cgp_type]
pub trait HasOwnerType {
    type Owner;
}

#[cgp_fn]
#[handle_log]
pub fn log_pair_beside_other(&self, seller: &User, shop: &Shop, buyer: &User) {
    log_info!(seller = seller, id = 1_u32, shop = shop, buyer = buyer; "sale");
}

#[cgp_fn]
#[handle_log]
#[use_type(HasOwnerType.Owner)]
pub fn log_abstract_pair(&self, old: &Owner, new: &Owner) {
    log_info!(old = old, new = new; "owner");
}

#[cgp_fn]
#[handle_log]
pub fn log_generic_pair<T, U>(&self, first: &T, second: &U, third: &T) {
    log_info!(first = first, second = second, third = third; "generic");
}

#[cgp_fn]
#[handle_log]
pub fn log_same_name(&self, user: &User, old: &archive::User) {
    log_info!(user = user, old = old; "same name");
}

#[cgp_fn]
#[handle_log]
pub fn log_borrowed(&self, name: &Name<'_>, nick: Option<&str>) {
    log_info!(name = name, nick = nick; "borrowed");
}

#[cgp_fn]
#[handle_log]
pub fn log_owned_beside_borrowed(&self, first: User, second: &User) {
    log_info!(first = first, second = second; "owned");
}

#[cgp_fn]
#[handle_log]
pub fn log_in_shorthand(&self, user: &User, shop: &Shop) {
    log_info!(?user, shop = shop; "shorthand");
}

fn main() {}
