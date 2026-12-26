//! A getter trait with a generic owned return beside an owned `String`.
//!
//! Both returns need `Copy`, and rustc reports each one at the attribute. The tool words both
//! errors as one `[CGP-E071]` on both getters. Its help for `key` offers the bound `Key: Copy`
//! beside a reference, and its help for `label` a reference alone.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasEntry<Key> {
    fn key(&self) -> Key;

    fn label(&self) -> String;
}

fn main() {}
