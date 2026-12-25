//! Owned getters that return a tuple with a `String` in it.
//!
//! rustc's message for a tuple ends in "is not satisfied in `(String, u8)`", which the tool does
//! not take for a getter's error. So `HasPair` keeps rustc's error. Beside the owned `name` of
//! `HasPairAndName`, the `[CGP-E071]` names both getters, and rustc's error on the tuple stays too.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
