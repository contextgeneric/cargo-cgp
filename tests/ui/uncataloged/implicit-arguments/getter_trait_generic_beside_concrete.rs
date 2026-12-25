//! A getter trait with a generic owned return beside an owned `String`.
//!
//! Both returns need `Copy`, and rustc reports each one at the attribute. The tool words both
//! errors as the `[CGP-E071]` of `label`, the one getter whose type it reads, and shows it once. So
//! nothing tells that `key` needs `Key: Copy`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasEntry<Key> {
    fn key(&self) -> Key;

    fn label(&self) -> String;
}

fn main() {}
