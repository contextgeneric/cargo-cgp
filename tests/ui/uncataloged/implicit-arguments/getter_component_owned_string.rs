//! A `#[cgp_getter]` component whose owned return is `String`.
//!
//! `#[cgp_getter]` copies an owned return through `copy_value` in the `UseFields` impl it writes,
//! which requires the declared return type to be `Copy`. `String` is not `Copy`, so rustc reports
//! `String: Copy` at the attribute.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> String;
}

fn main() {}
