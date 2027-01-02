//! A builder step called on the builder of a struct that has no fields.
//!
//! `build_config` sets the field `config`, which `App` does not declare. The type of this builder
//! has no marker parameter, since the struct has no field to track. The block leads with
//! ``[CGP-E051] missing field `config` on `App` ``, as for a struct with another field, and the
//! tree names the builder in words.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E110

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> u8 {
    1
}

fn main() {
    let _ = App::builder().build_config();
}
