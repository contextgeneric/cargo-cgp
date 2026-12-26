//! A header that a macro of the program writes, whose derived name does not resolve.
//!
//! The provider is an argument of the macro, and the `#[cgp_impl]` that takes it stands in the
//! macro's body. Today, the help writes a `#[cgp_provider]` that the program does not have.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: usability
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: AreaKey,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

macro_rules! provide {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl AreaCalculator {
            fn area(&self) -> f64 {
                1.0
            }
        }
    };
}

// MISTAKE: the header derives `AreaCalculatorComponent`, where the key is `AreaKey`.
provide!(UnitArea);

fn main() {}
