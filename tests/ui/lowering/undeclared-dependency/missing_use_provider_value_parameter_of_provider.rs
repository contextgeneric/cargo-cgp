//! A provider whose own type names the component's parameter, `ShowAs<Value>`, and that calls
//! `Value::describe` without a bound on it.
//!
//! `Value` is the type of the value and no inner provider, so the fix is an ordinary bound. The
//! tool takes a parameter of the provider's own type for an inner provider, so it reports a
//! `[CGP-E031]` with a wrong help.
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

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> u32;
}

#[cgp_impl(new ShowAs<Value>)]
impl<Value> Shower<Value> {
    fn show(&self, value: &Value) -> u32 {
        Value::describe(value)
    }
}

fn main() {}
