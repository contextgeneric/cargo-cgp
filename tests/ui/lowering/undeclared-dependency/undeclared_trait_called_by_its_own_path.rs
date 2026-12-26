//! Undeclared traits whose function a body calls through the trait's own path, as
//! `CanGreet::greet(self)`.
//!
//! rustc reports an unmet bound on the generated `__Context__` and not a missing method, so the
//! tool leaves its `E0277`. Nothing in the output says that `#[uses(CanGreet)]` declares the trait.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> bool;
}

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value) -> bool;
}

#[cgp_fn]
pub fn greet_by_trait(&self) -> bool {
    CanGreet::greet(self)
}

#[cgp_impl(new GreetByShowing)]
impl Greeter {
    fn greet(&self) -> bool {
        <Self as CanShow<u8>>::show(self, 1)
    }
}

fn main() {}
