//! A `#[cgp_getter]` component whose owned return is `String`.
//!
//! `#[cgp_getter]` copies an owned return through `copy_value` in the impls that it writes for
//! `UseFields`, `UseField`, and `WithProvider`. `copy_value` requires the declared return type to
//! be `Copy`. `String` is not `Copy`, so rustc reports `String: Copy` at the attribute. The tool
//! reads it as `[CGP-E071]` on the getter `name`, the provider trait's method that those impls
//! write. Its help says to return `&str`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> String;
}

fn main() {}
