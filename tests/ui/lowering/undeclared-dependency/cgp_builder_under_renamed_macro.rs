//! A `#[cgp_builder]` body out of order, under the macro's renamed import.
//!
//! The tool knows a composite by the macro's definition, so the import changes nothing, and the
//! `[CGP-E072]` names the step to call first.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E072

use cgp::prelude::*;

pub struct Config;

pub struct Database;

pub struct Cache;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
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

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn empty_cache(&self) -> Cache {
    Cache
}

use cgp::prelude::cgp_builder as composite;

#[composite]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_renamed(self) -> Built {
    self.build_database().build_config()
}

fn main() {}
