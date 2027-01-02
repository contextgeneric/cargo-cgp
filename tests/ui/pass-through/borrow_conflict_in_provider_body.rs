//! The body of a `#[cgp_impl]` borrows `self` in the head of a `match` and again, mutably, in an
//! arm, while a temporary keeps the first borrow. Both labels of the `E0502` must be on the `self`
//! of their line, and not on the attribute, which replaces each `self` by the context.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

pub trait CanLook {
    fn look(&self) -> Option<u32>;
}

pub trait HasView<'a> {
    type View: CanLook;
    fn view(&'a self) -> Self::View;
}

pub trait CanRecord {
    fn record(&mut self, value: u32) -> u32;
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&mut self) -> Option<u32>;
}

#[cgp_impl(new RunByView)]
#[uses(CanRecord)]
impl Runner
where
    Self: for<'a> HasView<'a>,
{
    fn run(&mut self) -> Option<u32> {
        match self.view().look()? {
            0 => None,
            value => Some(self.record(value)),
        }
    }
}

fn main() {}
