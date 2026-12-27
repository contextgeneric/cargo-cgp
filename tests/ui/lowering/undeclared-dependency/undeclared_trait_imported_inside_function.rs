//! A `#[cgp_fn]` that a function holds, with an undeclared trait that the same function imports
//! under another name.
//!
//! The message has the name of the declaration, `CanGreet`. Nothing brings that name into scope
//! there, so the tool gives no help that writes it. The fix is `#[uses(Greets)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

pub mod traits {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> u32;
    }
}

pub fn run() {
    use cgp::prelude::*;

    use crate::traits::CanGreet as Greets;

    #[cgp_fn]
    fn greet_twice(&self) -> u32 {
        self.greet() * 2
    }
}

fn main() {}
