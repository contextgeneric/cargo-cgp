//! `#[cgp_fn]` bodies that call an undeclared trait as `Self::method(self, …)`, or with an argument
//! that `#[uses]` cannot name.
//!
//! The tool reports `[CGP-E030]` for each one, and writes a type of another module by its own name,
//! `Circle`. In the path form it matches the written `self` with the method's first argument after
//! the receiver, so it does not read the type of `1_u32`, and the help asks for the type in place
//! of `T`. The help asks for it too when the argument is a parameter of the function or the context
//! itself.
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

#[cgp_component(PairFormatter)]
pub trait CanFormatPair<T> {
    fn format_pair(&self, value: T) -> String;
}

#[cgp_fn]
pub fn by_path(&self) -> u64 {
    Self::get_count(self)
}

#[cgp_fn]
pub fn pair_by_path(&self) -> String {
    Self::format_pair(self, 1_u32)
}

pub mod shapes {
    pub struct Circle;
}

#[cgp_fn]
pub fn pair_of_circle(&self) -> String {
    self.format_pair(shapes::Circle)
}

#[cgp_fn]
pub fn pair_of_param<Shape>(&self, shape: Shape) -> String {
    self.format_pair(shape)
}

#[cgp_fn]
pub fn pair_of_self(&self) -> String {
    self.format_pair(self)
}

fn main() {}
