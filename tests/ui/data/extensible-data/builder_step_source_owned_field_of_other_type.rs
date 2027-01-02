//! A builder step whose source reads a field by value with another type than the field's.
//!
//! `connect_server` reads `#[implicit] port: u32` through `CopyField`, while `App`'s `port` field
//! is a `u16`. The call-site anchor types the receiver as the builder with `port` set, through
//! `build_port`'s trait. The `Value` of `CopyField`'s `ValueGetter` on that builder resolves to
//! `u16` where `u32` is required. The step's call therefore fails with an `E0599`. The tool names
//! the field on `App`, the struct the builder builds, under `[CGP-E051]`: field `port` on `App` has
//! type `u16`, but `u32` is required.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E112

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub struct Server {
    pub port: u32,
}

#[derive(CgpData)]
pub struct App {
    pub port: u16,
    pub server: Server,
}

#[cgp_fn]
#[builder(port => build_port)]
pub fn default_port(&self) -> u16 {
    8080
}

#[cgp_fn]
#[builder(server => build_server)]
pub fn connect_server(&self, #[implicit] port: u32) -> Server {
    Server { port }
}

fn main() {
    let _: App = App::builder()
        .build_port()
        .build_server()
        .finalize_build();
}
