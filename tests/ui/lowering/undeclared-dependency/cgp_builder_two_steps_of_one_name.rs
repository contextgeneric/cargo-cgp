//! A `#[cgp_builder]` body out of order, in a crate where two builder steps have the called name.
//!
//! `other` declares a `build_database` of its own, which the chain does not use. The tool passes it
//! over for the one that the chain declares.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E072

use cgp::prelude::*;

pub mod other {
    use cgp::prelude::*;

    use super::Database;

    #[cgp_fn(BuildOtherDatabase)]
    #[builder(database => build_database)]
    pub fn other_database(&self) -> Database {
        Database
    }
}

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
pub fn build_backwards(self) -> Built {
    self.build_database().build_config()
}

fn main() {}
