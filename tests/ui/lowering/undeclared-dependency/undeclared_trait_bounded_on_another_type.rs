//! `#[cgp_fn]` bodies that call an undeclared trait on the context, while the function bounds
//! another parameter by that trait.
//!
//! The tool takes a trait for declared when any bound of the impl names it, whatever type the bound
//! is on. So `where Friend: CanGreet` hides the missing `#[uses(CanGreet)]`, and rustc's `E0599`
//! stays on the call through `self`. `shout_both` does the same with the trait of a `#[cgp_fn]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_fn]
pub fn greet_both<Friend>(&self, friend: &Friend)
where
    Friend: CanGreet,
{
    friend.greet();
    self.greet();
}

#[cgp_fn]
pub fn shout(&self, #[implicit] name: &str) {
    println!("{name}!");
}

#[cgp_fn]
pub fn shout_both<Friend>(&self, friend: &Friend)
where
    Friend: Shout,
{
    friend.shout();
    self.shout();
}

fn main() {}
