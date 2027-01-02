//! A builder step whose source reads a non-`Copy` field through a bare owned `#[implicit]`.
//!
//! `connect_database` reads `#[implicit] config: Config`, which reads through `CopyField` and needs
//! `Config: Copy`. `Config` holds a `String`. The call-site anchor types the receiver as the
//! builder with `config` set, through `build_config`'s trait. The block leads with `[CGP-E131]` on
//! the field `config` of `App`, the struct the builder builds. Its help says to borrow the field as
//! `config: &Config`, or to clone it with `#[implicit(CloneField)]`. rustc's suggestion to annotate
//! `Config` with `#[derive(Clone, Copy)]` is gone.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E131

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}
pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config {
        url: "db://main".to_owned(),
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: Config) -> Database {
    Database { url: config.url }
}

fn main() {
    let _: App = App::builder()
        .build_config()
        .build_database()
        .finalize_build();
}
