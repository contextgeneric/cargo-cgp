//! Two getter traits in one crate whose owned returns are not `Copy`.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires the return
//! type to be `Copy`. `HasName::name` returns a `String` and `HasNick::nick` an
//! `Option<String>`. rustc reports `String: Copy` at each trait's attribute, once for each trait.
//! The tool reads each as `[CGP-E071]` on the getter of the trait at its caret alone: `name` at
//! the first and `nick` at the second.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> String;
}

#[cgp_auto_getter]
pub trait HasNick {
    fn nick(&self) -> Option<String>;
}

fn main() {}
