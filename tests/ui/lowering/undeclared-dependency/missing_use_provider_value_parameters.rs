//! Type parameters of values, through which a definition calls a function that one provider trait
//! declares.
//!
//! No attribute imports such a parameter, so the fix is an ordinary bound. The tool leaves rustc's
//! errors, whose suggestions write that bound: for the parameter of a component whose function is
//! passed on, which stands inside an argument of the component's trait, and for that of a function
//! in a `#[cgp_module]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: none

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
