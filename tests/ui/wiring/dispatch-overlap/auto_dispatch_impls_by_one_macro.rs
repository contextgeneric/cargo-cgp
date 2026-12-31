//! Impls of `#[cgp_auto_dispatch]` traits that a macro of the program writes.
//!
//! `no_area!` writes the impls for `String` and `Vec<u8>` at one place, in its definition, so each
//! error has both of them at its caret. The tool takes the one for the type that rustc's message
//! names. `no_size!` writes one impl.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle;

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0
    }
}

macro_rules! no_area {
    ($($ty:ty),*) => {
        $(
            impl HasArea for $ty {
                fn area(&self) -> f64 {
                    0.0
                }
            }
        )*
    };
}

no_area!(String, Vec<u8>);

#[cgp_auto_dispatch]
pub trait HasSize {
    fn size(&self) -> f64;
}

macro_rules! no_size {
    ($ty:ty) => {
        impl HasSize for $ty {
            fn size(&self) -> f64 {
                0.0
            }
        }
    };
}

no_size!(String);

fn main() {}
