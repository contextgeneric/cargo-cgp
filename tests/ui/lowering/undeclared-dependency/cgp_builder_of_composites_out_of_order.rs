//! `#[cgp_builder]` bodies whose chains hold another composite, called out of order.
//!
//! A composite is a builder step too. The tool names `build_storage` as the step to call first in
//! one body, and as the step that runs too early in the other.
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
pub fn build_storage(self) -> Built {
    self.build_config().build_database()
}

#[cgp_builder]
#[use_builder(BuildStorage => WithStorage, BuildCache => Built)]
pub fn build_all(self) -> Built {
    self.build_cache().build_storage()
}

#[cgp_builder]
#[use_builder(BuildCache => WithCache, BuildStorage => Built)]
pub fn build_all_backwards(self) -> Built {
    self.build_storage().build_cache()
}

fn main() {}
