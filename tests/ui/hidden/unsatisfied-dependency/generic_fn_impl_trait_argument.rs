//! A generic function that takes its context as `impl HasPort` and calls a consumer method that the
//! argument is not bounded by.
//!
//! The `[CGP-E129]` names the cause. It has no help, since a signature cannot write the bound
//! `impl HasPort: CanGreet`. The fix is `impl HasPort + CanGreet`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E129

use cgp::prelude::*;

pub trait HasPort {
    fn port(&self) -> u16;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

pub fn run(context: &impl HasPort) -> u32 {
    context.greet() + u32::from(context.port())
}

fn main() {}
