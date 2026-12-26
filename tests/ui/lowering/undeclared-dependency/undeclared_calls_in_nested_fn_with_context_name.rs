//! Functions inside a provider's method that call an undeclared trait on a type parameter of their
//! own, which has the name of the provider's context.
//!
//! A function inside another one cannot use the parameters around it, so its `Context` is not the
//! provider's, and `#[uses]` cannot bound it. The tool compares the two by name, and reports a
//! `[CGP-E030]` for each call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_impl(new GreetInside)]
impl<Context> Greeter for Context {
    fn greet(&self) -> u32 {
        fn by_method<Context>(value: &Context) -> u32 {
            value.greet()
        }

        fn by_path<Context>(value: &Context) -> u32 {
            Context::greet(value)
        }

        by_method(&1_u8) + by_path(&2_u8)
    }
}

fn main() {}
