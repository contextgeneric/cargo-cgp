//! `#[cgp_fn]` bodies that call `get_count` on different receivers.
//!
//! The tool reports `[CGP-E030]` for a `let` annotated `&Self`, and for each receiver without a
//! type that it can read off a signature: the result of a call, or a `let` that holds one. It does
//! not check that such a receiver is the context, so it also reports the calls on a `String` and on
//! a clone of the parameter `Value`, where `#[uses]` is not the fix. It leaves the `let` annotated
//! `&_`, although that one is the context, and the call on a `String` in a function that declares
//! `GetCount`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_fn]
pub fn annotated(&self) -> u64 {
    let context: &Self = self;
    context.get_count()
}

#[cgp_fn]
pub fn inferred(&self) -> u64 {
    let context: &_ = self;
    context.get_count()
}

#[cgp_fn]
#[uses(Clone)]
pub fn cloned(&self) -> u64 {
    self.clone().get_count()
}

#[cgp_fn]
pub fn of_string(&self) -> u64 {
    String::new().get_count()
}

#[cgp_fn]
#[uses(GetCount)]
pub fn of_string_declared(&self) -> u64 {
    String::new().get_count()
}

#[cgp_fn]
pub fn of_binding(&self) -> u64 {
    let text = String::new();
    text.get_count()
}

#[cgp_fn]
pub fn of_value<Value: Clone>(&self, value: &Value) -> u64 {
    value.clone().get_count()
}

fn main() {}
