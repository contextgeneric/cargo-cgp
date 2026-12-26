//! A method of a `#[cgp_impl]` for a concrete context takes `&self` and calls a method that needs
//! `&mut self`. The `help` of the `E0596` must write `&mut self` into the receiver, and must not
//! edit the name of the context in the header of the `impl`.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

pub trait CanRecord {
    fn record(&mut self) -> u8;
}

pub struct App;

impl CanRecord for App {
    fn record(&mut self) -> u8 {
        1
    }
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self) -> u8;
}

#[cgp_impl(new RunByRecord)]
impl Runner for App {
    fn run(&self) -> u8 {
        self.record()
    }
}

fn main() {}
