//! Bodies that call methods of traits that are not CGP's on the context, without declaring them.
//!
//! `ToString`, `Default`, and the program's own `Weigh` are ordinary traits. `#[uses]` could
//! declare each of them, but the tool looks for the called method among CGP traits alone. So it
//! leaves rustc's `E0599`, which names the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u64;
}

#[cgp_fn]
pub fn shown(&self) -> String {
    self.to_string()
}

#[cgp_impl(new GreetDefault)]
impl Greeter {
    fn greet(&self) -> u64 {
        let _ = Self::default();
        0
    }
}

pub trait Weigh {
    fn weigh(&self) -> u64;
}

#[cgp_impl(new GreetWeight)]
impl Greeter {
    fn greet(&self) -> u64 {
        self.weigh()
    }
}

fn main() {}
