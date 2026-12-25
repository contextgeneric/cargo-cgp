//! A `macro_rules!` macro that writes two calls of one method name, one on the context and one on
//! the parameter `Value`.
//!
//! The two calls share the caret, and rustc reports each of them. The tool reads the last call at a
//! caret for both reports. When the call on the context is last, it prints one `[CGP-E030]`, and
//! the missing bound on `Value` does not show. When the call on `Value` is last, it leaves both
//! errors as rustc wrote them.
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

macro_rules! both {
    ($first:expr, $second:expr, $method:ident) => {
        $first.$method() + $second.$method()
    };
}

#[cgp_component(Greeter)]
pub trait CanGreet<Value> {
    fn greet(&self, value: &Value) -> u64;
}

#[cgp_impl(new GreetContextLast)]
impl<Value> Greeter<Value> {
    fn greet(&self, value: &Value) -> u64 {
        both!(value, self, get_count)
    }
}

#[cgp_impl(new GreetContextFirst)]
impl<Value> Greeter<Value> {
    fn greet(&self, value: &Value) -> u64 {
        both!(self, value, get_count)
    }
}

fn main() {}
