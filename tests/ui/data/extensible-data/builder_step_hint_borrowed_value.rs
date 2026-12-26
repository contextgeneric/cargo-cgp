//! Builder steps that give a borrowed string, for an owned field and for a borrowed one.
//!
//! `build_title` gives a `&'a str`, and the field `title` is a `String`, so the step cannot set it
//! and no `help` offers it. The step `build_label` gives a `&'a str` too, and its field is one but
//! for the lifetime, so the `help` for `label` names it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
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
