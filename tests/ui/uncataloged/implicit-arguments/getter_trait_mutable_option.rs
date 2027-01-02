//! Owned getters that take `&mut self`.
//!
//! The help of the `[CGP-E071]` writes each one with `&mut self`. The macro then lends the value of
//! an `Option` as `&mut`, so `nickname` returns `Option<&mut str>`, and an `Option<&str>` does not
//! compile.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasNicknames {
    fn name(&mut self) -> String;

    fn nickname(&mut self) -> Option<String>;
}

fn main() {}
