//! A macro of the program that writes a `#[cgp_auto_dispatch]` trait with an impl for `String`,
//! called twice.
//!
//! Each call gives a conflict of its own, and both have the same two places in the macro. The tool
//! finds the impls of both calls at the carets, four in all, and keeps rustc's `E0119`s. They name
//! neither `#[cgp_auto_dispatch]` nor a fix. One call alone gets a `[CGP-E023]`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none
//@varies-under-threads: two errors at one place differ only in the macro call that wrote them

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
