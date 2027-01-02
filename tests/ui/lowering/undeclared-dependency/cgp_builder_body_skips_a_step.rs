//! A `#[cgp_builder]` body that skips the middle step of its chain.
//!
//! The chain declares `BuildConfig`, `BuildDatabase`, then `BuildCache`, so the impl bounds
//! `BuildCache` on `WithDatabase`, the output of `build_database`. The body calls `build_cache` on
//! the output of `build_config`, and rustc reports it at the definition. `cargo-cgp` reads it as
//! `[CGP-E072]`: the step runs on `WithDatabase`, the output of `build_database` in the chain. Its
//! help says to call `build_database` first, the step the body skipped.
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
#[use_builder(BuildConfig => WithConfig, BuildDatabase => WithDatabase, BuildCache => Built)]
pub fn build_skipping(self) -> Built {
    self.build_config().build_cache().build_database()
}

fn main() {}
