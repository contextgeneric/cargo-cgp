//! A method of a `#[cgp_impl]` takes `&self` and calls a method that needs `&mut self`. The `E0596`
//! must be on the `self` of the call, and its `help` must write `&mut self` into the receiver,
//! which the macro replaces by a parameter of its own.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

pub trait CanRecord {
    fn record(&mut self) -> u8;
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self) -> u8;
}

#[cgp_impl(new RunByRecord)]
#[uses(CanRecord)]
impl Runner {
    fn run(&self) -> u8 {
        self.record()
    }
}

fn main() {}
