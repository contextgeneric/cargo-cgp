//! Builder steps whose value and field name one type in two ways.
//!
//! `Ascii::Text` stands for `String`. `build_title` gives the associated type for a `String` field,
//! and `build_body` a `String` for a field of the associated type. Both steps set their fields, and
//! no `help` names them.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub trait Encoding {
    type Text;
}

pub struct Ascii;

impl Encoding for Ascii {
    type Text = String;
}

#[derive(CgpData)]
pub struct Page {
    pub title: String,
    pub body: <Ascii as Encoding>::Text,
}

#[cgp_fn]
#[builder(title => build_title)]
pub fn default_title(&self) -> <Ascii as Encoding>::Text {
    "Untitled".to_owned()
}

#[cgp_fn]
#[builder(body => build_body)]
pub fn default_body(&self) -> String {
    String::new()
}

fn main() {
    let _page: Page = Page::builder().finalize_build();
}
