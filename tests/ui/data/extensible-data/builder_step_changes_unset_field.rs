//! A builder step that changes a field which the builder has not set yet.
//!
//! `add_port` changes the field `count` of the partial record. `App::builder()` has set no field,
//! so the step has nothing to change. The message names the field that is not set, as it does for a
//! step that reads one. Setting it does not make this step compile, since a partial record does not
//! lend a field by `&mut` in this version of `cgp`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E119

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct App {
    pub count: u32,
    pub port: u16,
}

#[cgp_fn]
#[builder(port => add_port)]
pub fn port(&mut self, #[implicit] count: &mut u32) -> u16 {
    *count += 1;
    8080
}

fn main() {
    let _ = App::builder().add_port();
}
