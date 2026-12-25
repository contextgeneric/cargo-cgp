//! `#[cgp_impl]` bodies with a `&mut self` receiver that call an undeclared trait inside a closure
//! and as an argument.
//!
//! The closure captures `self`, whose type the tool reads off the method's signature, so it reports
//! `[CGP-E030]` in both.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_fn]
pub fn get_count(&self, #[implicit] count: &u64) -> u64 {
    *count
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&mut self) -> u64;
}

#[cgp_impl(new GreetCaptured)]
impl Greeter {
    fn greet(&mut self) -> u64 {
        let count = || self.get_count();
        count()
    }
}

#[cgp_impl(new GreetNested)]
impl Greeter {
    fn greet(&mut self) -> u64 {
        u64::max(self.get_count(), 1)
    }
}

fn main() {}
