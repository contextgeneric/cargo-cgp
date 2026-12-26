//! `#[cgp_fn]` bodies that call an undeclared trait on the context, while the function bounds
//! another parameter by that trait.
//!
//! `where Friend: CanGreet` declares nothing for the context, so the call through `self` gets a
//! `[CGP-E030]`. `shout_both` does the same with the trait of a `#[cgp_fn]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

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
