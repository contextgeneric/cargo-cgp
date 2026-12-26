//! A `#[cgp_fn]` that a function holds, with an undeclared trait that the same function imports
//! under another name.
//!
//! The tool reads the names of the module alone, and not the imports inside a function. So the
//! message has the name of the declaration, `CanGreet`, which nothing brings into scope there. The
//! fix is `#[uses(Greets)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
