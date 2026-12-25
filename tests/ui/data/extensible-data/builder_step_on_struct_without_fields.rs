//! A builder step called on the builder of a struct that has no fields.
//!
//! `build_config` sets the field `config`, which `App` does not declare. The tool knows a builder
//! by its marker parameters, and the builder of a struct without fields has none. So the block
//! names the generated type `__PartialApp` and its unmet `UpdateField` bound. For a struct with
//! another field, it reads ``missing field `config` on `App` `` instead.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E117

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
