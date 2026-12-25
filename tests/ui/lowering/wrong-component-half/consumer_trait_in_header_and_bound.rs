//! One `#[cgp_impl]` that names a consumer trait both in its header and in the bound of its inner
//! provider.
//!
//! Each name gets an `E0107` of its own, so the tool reports the header as `[CGP-E032]` and the
//! bound as `[CGP-E034]`, and drops the errors that follow from either.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032 CGP-E034

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanLeave {
    fn leave(&self);
}

#[cgp_impl(new GreetAndLeave<Inner>)]
#[use_provider(Inner: CanLeave)]
impl<Inner> CanGreet {
    fn greet(&self) {}
}

fn main() {}
