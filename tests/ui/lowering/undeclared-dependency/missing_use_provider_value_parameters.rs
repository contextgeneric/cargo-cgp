//! Type parameters of values, through which a definition calls a function that one provider trait
//! declares.
//!
//! No attribute imports such a parameter, so the fix is an ordinary bound. The tool takes each for
//! an inner provider and reports `[CGP-E031]`: the parameter of a component whose function is
//! passed on, one that an argument of the component's trait holds, and one of a function in a
//! `#[cgp_module]`.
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

#[cgp_impl(new ShowAll<Inner>)]
#[use_provider(Inner: Describer)]
impl<Inner, Value> Shower<Vec<Value>> {
    fn show(&self, values: &Vec<Value>) -> u32 {
        Inner::describe(self) + values.iter().map(Value::describe).sum::<u32>()
    }
}

#[cgp_module]
pub mod values {
    pub fn describe_one<Value>(&self, value: &Value) -> u32 {
        Value::describe(value)
    }
}

fn main() {}
