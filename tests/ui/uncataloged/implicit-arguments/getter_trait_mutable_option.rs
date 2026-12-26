//! Owned getters that take `&mut self`.
//!
//! The help writes each one with `&self`. With the `&mut self` of the trait, `Option<&str>` does
//! not compile, since the macro borrows an `Option` as the receiver is borrowed.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasNicknames {
    fn name(&mut self) -> String;

    fn nickname(&mut self) -> Option<String>;
}

fn main() {}
