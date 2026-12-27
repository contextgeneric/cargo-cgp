//! Builder steps whose value holds a type that each call chooses, for a field of another shape.
//!
//! `build_title` gives a `Vec<T>` and `build_square` a `(T, T)`, and no `T` makes the first a
//! `String` or the second a `(u8, u16)`. The `help` offers both all the same, and following it
//! gives another error. `build_body` gives a `Vec<T>` for a `Vec<u8>`, and `build_notes` any `T`,
//! so these two can set their fields.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Page {
    pub title: String,
    pub body: Vec<u8>,
    pub notes: String,
    pub size: (u8, u16),
}

#[cgp_fn]
#[builder(title => build_title)]
pub fn no_items<T>(&self) -> Vec<T> {
    Vec::new()
}

#[cgp_fn]
#[builder(body => build_body)]
pub fn no_bytes<T>(&self) -> Vec<T> {
    Vec::new()
}

#[cgp_fn]
#[builder(notes => build_notes)]
pub fn default_notes<T: Default>(&self) -> T {
    T::default()
}

#[cgp_fn]
#[builder(size => build_square)]
pub fn square<T: Default>(&self) -> (T, T) {
    (T::default(), T::default())
}

fn main() {
    let _page: Page = Page::builder().finalize_build();
}
