//! A `#[cgp_builder]` body with two chains, each of whose branches calls a step too early.
//!
//! Both chains declare `BuildCache` and `BuildConfig`, on different outputs. The tool takes the
//! first bound of a step whose input it can explain, whichever branch the call is in. For
//! `build_cache` that is the first chain's, and for `build_config` the second chain's.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
#[use_builder(BuildConfig => WithConfig, BuildDatabase => WithBoth, BuildCache => Built)]
#[use_builder(BuildDatabase => WithDatabase, BuildCache => WithStore, BuildConfig => Built)]
pub fn build_either(self, config_first: bool) -> Built {
    if config_first {
        self.build_cache().build_config().build_database()
    } else {
        self.build_database().build_config().build_cache()
    }
}

fn main() {}
