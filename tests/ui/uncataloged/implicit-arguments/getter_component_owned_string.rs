//! A `#[cgp_getter]` component whose owned return is `String`.
//!
//! `#[cgp_getter]` copies an owned return through `copy_value` in the `UseFields` impl it writes,
//! which requires the declared return type to be `Copy`. `String` is not `Copy`, so rustc reports
//! `String: Copy` at the attribute. The tool reads it as `[CGP-E071]` on the getter `name`, the
//! provider trait's method that the `UseFields` impl writes. Its help says to return `&str`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> String;
}

fn main() {}
