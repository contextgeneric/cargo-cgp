//! Builder steps that give a borrowed string, for an owned field and for a borrowed one.
//!
//! `build_title` gives a `&'a str`, and the field `title` is a `String`, so the step cannot set it.
//! The `help` offers the step all the same, since its type holds a lifetime of the step. The one
//! for `label` is right, since that field is a `&'a str` too.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Page<'a> {
    pub title: String,
    pub label: &'a str,
}

#[cgp_fn]
#[builder(title => build_title)]
pub fn default_title<'a>(&self) -> &'a str {
    "Untitled"
}

#[cgp_fn]
#[builder(label => build_label)]
pub fn default_label<'a>(&self) -> &'a str {
    "none"
}

fn main() {
    let _page: Page<'_> = Page::builder().finalize_build();
}
