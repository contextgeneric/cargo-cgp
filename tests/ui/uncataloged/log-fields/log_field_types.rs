//! Log fields of generic, opaque, and associated types, and of a tuple.
//!
//! The help for a tuple logs it through `Debug`. A `Vec<T>` gets no help, since the tool asks for
//! `Debug` without the function's own bound `T: Debug`. For `Items::Item`, the help bounds the
//! context by `Iterator`, and for an `impl Debug` it bounds the type that the function writes,
//! neither of which compiles. The tool keeps rustc's `E0277` for the hidden type of a call, and for
//! an associated type of another one.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E083

use core::fmt::Debug;

use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn log_tuple(&self, item: &(u8, String)) {
    log_info!(item = item; "tuple");
}

#[cgp_fn]
#[handle_log]
pub fn log_list<T: Debug>(&self, items: &Vec<T>) {
    log_info!(items = items; "list");
}

#[cgp_fn]
#[handle_log]
pub fn log_item<Items: Iterator>(&self, item: &Items::Item) {
    log_info!(item = item; "item");
}

#[cgp_fn]
#[handle_log]
pub fn log_opaque(&self, item: &impl Debug) {
    log_info!(item = item; "opaque");
}

fn hidden() -> impl Debug {
    1_u32
}

#[cgp_fn]
#[handle_log]
pub fn log_hidden(&self) {
    log_info!(item = hidden(); "hidden");
}

#[cgp_type]
pub trait HasUserType {
    type User;
}

#[cgp_type]
pub trait HasShopType {
    type Shop: HasUserType;
}

#[cgp_fn]
#[handle_log]
#[use_type(HasShopType.Shop)]
pub fn log_nested(&self, user: &<Shop as HasUserType>::User) {
    log_info!(user = user; "nested");
}

fn main() {}
