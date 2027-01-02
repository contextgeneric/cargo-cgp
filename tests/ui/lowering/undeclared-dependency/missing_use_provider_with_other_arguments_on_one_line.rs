//! A higher-order provider that calls an inner provider it never imports twice on one line, with
//! arguments of different types, beside an error that is not about CGP.
//!
//! The two calls need `Pairer<u8>` and `Pairer<bool>`. The headlines name the inner provider alone,
//! so only the helps tell the two apart, and the tool has to report both.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E031

use cgp::prelude::*;

#[cgp_component(Pairer)]
pub trait CanPair<A> {
    fn pair(&self, first: A) -> u32;
}

#[cgp_component(BothPairer)]
pub trait CanPairBoth {
    fn pair_both(&self) -> u32;
}

#[cgp_impl(new PairWith<Inner>)]
impl<Inner> BothPairer {
    fn pair_both(&self) -> u32 {
        Inner::pair(self, 1_u8) + Inner::pair(self, true)
    }
}

pub fn pair_text() -> u32 {
    String::new().pair(1_u8)
}

fn main() {}
