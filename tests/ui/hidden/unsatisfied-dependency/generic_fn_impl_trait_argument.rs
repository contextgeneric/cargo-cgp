//! A generic function that takes its context as `impl HasPort` and calls a consumer method that the
//! argument is not bounded by.
//!
//! The `[CGP-E129]` names the cause. Its help asks for the bound `impl HasPort: CanGreet`, which a
//! signature cannot write. The fix is `impl HasPort + CanGreet`, as rustc's own help says.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
