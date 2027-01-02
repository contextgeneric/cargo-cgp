//! A `#[cgp_builder]` body that calls the first step of its chain twice.
//!
//! The second call runs on `WithConfig`, the step's own output, and nothing in the chain leads to
//! the step again. The `[CGP-E072]` says that the chain has run `build_config`, and its help
//! removes the call. rustc's help bounds `WithConfig` in the chain, which cannot fix the body.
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

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_twice(self) -> Built {
    self.build_config().build_config().build_database()
}

fn main() {}
