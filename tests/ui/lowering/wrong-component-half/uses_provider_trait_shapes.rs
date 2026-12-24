//! Provider traits as dependencies of the context, in each construct and with each count of
//! arguments.
//!
//! `second_of_two` names its provider trait second, with an associated type that the help keeps.
//! `#[uses]` on a `#[cgp_module]` and a bound that the program writes on `Self` make the same
//! mistake, so each is `[CGP-E037]`. The dependency of `too_many` has more arguments than a
//! forgotten context explains, which is an arity mistake of the program's own. The header of
//! `GreetExplicit` names its context, so the tool does not know the bound as one of `#[uses]`. Both
//! keep rustc's `E0107`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E037

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

#[cgp_component(Mapper)]
pub trait CanMap<Input> {
    type Output;

    fn map(&self, input: Input) -> Self::Output;
}

#[cgp_fn]
#[uses(CanGreet, Mapper<u8, Output = u16>)]
pub fn second_of_two(&self) {}

#[cgp_module]
#[uses(Greeter)]
pub mod greetings {
    use super::Greeter;

    pub fn hail(&self) {}
}

#[cgp_fn]
pub fn written_bound(&self)
where
    Self: Greeter,
{
}

#[cgp_fn]
#[uses(AreaCalculator<u8, u16, u32>)]
pub fn too_many(&self) {}

#[cgp_impl(new GreetExplicit)]
#[uses(AreaCalculator)]
impl<Context> Greeter for Context {
    fn greet(&self) {}
}

fn main() {}
