//! Owned getters that return a tuple with a `String` in it.
//!
//! rustc's message for a tuple ends in "is not satisfied in `(String, u8)`". The tool names the
//! getter in a `[CGP-E071]`, whose help returns the tuple by reference. `HasPairAndName` also has
//! the owned `name`, and rustc's two errors on it become one `[CGP-E071]` that names both getters.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasPair {
    fn pair(&self) -> (String, u8);
}

#[cgp_auto_getter]
pub trait HasPairAndName {
    fn pair(&self) -> (String, u8);

    fn name(&self) -> String;
}

fn main() {}
