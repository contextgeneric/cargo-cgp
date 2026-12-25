//! A builder step called on an optional builder.
//!
//! `to_optional` turns each field of the builder into an optional one, and `build_port` needs
//! `port` unset. The headline and the last line of the tree name the generated type `__PartialApp`
//! and the `Mapper` of its `UpdateField` impl, where a field that is set reads
//! ``field `port` of `App` is already set``. The tree names the builder in words, with `port` as
//! optional.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E116

use cgp::core::field::traits::HasBuilder;
use cgp::extra::field::impls::ToOptional;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub port: u16,
}

#[cgp_fn]
#[builder(port => build_port)]
pub fn default_port(&self) -> u16 {
    8080
}

fn main() {
    let _ = App::builder().to_optional().build_port();
}
