//! A builder step called on an optional builder.
//!
//! `to_optional` turns each field of the builder into an optional one, and `build_port` needs
//! `port` unset. The block leads with
//! ``[CGP-E051] field `port` of `App` is held as optional, but has to be unset ``, and the tree
//! names the builder in words, with `port` as optional.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E133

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
