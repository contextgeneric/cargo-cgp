//! A builder step on an optional builder that reads one field and sets another.
//!
//! `to_optional` holds every field as optional. `build_url` needs `url` unset, and the function
//! behind it reads `port`, which the builder has to hold as set. The cause on `url` says that it
//! has to be unset. The one on `port` names the generated type `__PartialApp`, and the `help` asks
//! to derive `HasField` for it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E111 CGP-E133

use cgp::core::field::traits::HasBuilder;
use cgp::extra::field::impls::ToOptional;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub port: u16,
    pub url: String,
}

#[cgp_fn]
#[builder(url => build_url)]
pub fn local_url(&self, #[implicit] port: &u16) -> String {
    format!("http://localhost:{port}")
}

fn main() {
    let _ = App::builder().to_optional().build_url();
}
