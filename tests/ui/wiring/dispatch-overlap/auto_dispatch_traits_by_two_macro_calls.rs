//! A macro of the program that writes a `#[cgp_auto_dispatch]` trait with an impl for `String`,
//! called twice.
//!
//! Each call gives a conflict of its own, and both have the same two places in the macro. The tool
//! finds the impls of both calls at the carets. Each `[CGP-E023]` names its trait by the path of
//! rustc's message, so the two do not read alike, and neither is dropped as a repeat.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

macro_rules! area_of_text {
    () => {
        use cgp::prelude::*;

        #[cgp_auto_dispatch]
        pub trait HasArea {
            fn area(&self) -> f64;
        }

        impl HasArea for String {
            fn area(&self) -> f64 {
                0.0
            }
        }
    };
}

pub mod first {
    area_of_text!();
}

pub mod second {
    area_of_text!();
}

fn main() {}
