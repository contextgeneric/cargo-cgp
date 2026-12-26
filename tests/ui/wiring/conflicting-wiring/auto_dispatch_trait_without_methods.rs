//! An impl of a `#[cgp_auto_dispatch]` trait that declares no method.
//!
//! The macro writes a dispatch walk for each method, so the blanket impl of `Marked` has no walk
//! among its bounds. The tool knows it by the macro that wrote it, and gives the `[CGP-E023]` of
//! any other trait.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E023

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait Marked {}

impl Marked for String {}

fn main() {}
