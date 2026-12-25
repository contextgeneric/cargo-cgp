//! Providers that call a function on the component's own parameter, `Value::describe(value)`,
//! without a bound on it.
//!
//! `Value` is the type that the component describes and no inner provider, so the fix is an
//! ordinary bound. The tool takes every unbounded type parameter for an inner provider when a
//! single provider trait declares the function. So it reports a `[CGP-E031]` for `describe`, which
//! a component declares, with a wrong help. It leaves `count_up`, which a `#[cgp_fn]` declares, as
//! rustc wrote it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E031

use cgp::prelude::*;

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> String;
}

#[cgp_fn]
pub fn count_up(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowDescribed)]
impl<Value> Shower<Value> {
    fn show(&self, value: &Value) -> String {
        Value::describe(value)
    }
}

#[cgp_impl(new ShowCounted)]
impl<Value> Shower<Value> {
    fn show(&self, value: &Value) -> String {
        Value::count_up(value).to_string()
    }
}

fn main() {}
