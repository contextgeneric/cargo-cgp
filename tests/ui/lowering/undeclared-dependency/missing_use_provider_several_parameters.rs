//! Inner providers of a component with two parameters, called without `#[use_provider]`.
//!
//! The help writes each parameter that the call fixes, as `Circle` and `u8`. It keeps the
//! component's own name, `Left`, where the tool cannot read the argument, as for `vec![left]`, and
//! where the type holds a lifetime, as for a string literal.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E031

use cgp::prelude::*;

#[cgp_component(Combiner)]
pub trait CanCombine<Left, Right> {
    fn combine(&self, left: Left, right: &Right) -> f64;
}

pub mod shapes {
    pub struct Circle;
}

#[cgp_impl(new CombineTwice<Inner>)]
impl<Left, Inner> Combiner<Left, u8> {
    fn combine(&self, left: Left, right: &u8) -> f64 {
        Inner::combine(self, vec![left], &shapes::Circle)
    }
}

#[cgp_impl(new CombineText<Inner>)]
impl<Inner> Combiner<u8, u8> {
    fn combine(&self, left: u8, right: &u8) -> f64 {
        Inner::combine(self, "text", right)
    }
}

fn main() {}
