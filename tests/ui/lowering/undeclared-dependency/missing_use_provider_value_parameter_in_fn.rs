//! A `#[cgp_fn]` that calls a component's function on its own parameter, `Value::describe`, without
//! a bound on it.
//!
//! `Value` is the type of the values and no inner provider, so the fix is an ordinary bound. In the
//! impl of a `#[cgp_fn]`, nothing tells such a parameter from an inner provider, so the tool
//! reports a `[CGP-E031]` with a wrong help.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E031

use cgp::prelude::*;

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> u32;
}

#[cgp_fn]
pub fn describe_all<Value>(&self, values: &[Value]) -> u32 {
    values.iter().map(Value::describe).sum()
}

fn main() {}
