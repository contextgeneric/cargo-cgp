//! A `#[cgp_builder]` composite whose chain sets a field that the builder already holds.
//!
//! `build_all` chains `build_config` and `build_database`. The builder already holds `config`, so
//! the composite's chain sets it a second time. The call-site anchor types the receiver as the
//! builder with `config` set, through `build_config`'s trait. The block leads with
//! ``[CGP-E051] field `config` of `App` is already set ``, through `BuildAll` and its
//! `BuildConfig`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E118

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

pub struct Config;

pub struct Database;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn open_database(&self) -> Database {
    Database
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_all(self) -> Built {
    self.build_config().build_database()
}

fn main() {
    let _ = App::builder().build_config().build_all();
}
