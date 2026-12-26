//! A `#[cgp_builder]` body whose second branch calls a step too early in the second chain.
//!
//! Both chains declare `BuildCache`, and the branch has called `build_database`, the first step of
//! the second chain. That chain runs `build_log` next, so `build_log` is the step to call first.
//! The tool takes the bound of the first chain, and names `build_config`, which cannot follow
//! there.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E072

use cgp::prelude::*;

pub struct Config;

pub struct Database;

pub struct Cache;

pub struct Log;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
    pub log: Log,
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

#[cgp_fn]
#[builder(log => build_log)]
pub fn open_log(&self) -> Log {
    Log
}

#[cgp_builder]
#[use_builder(BuildConfig => A, BuildCache => B, BuildDatabase => C, BuildLog => Built)]
#[use_builder(BuildDatabase => D, BuildLog => E, BuildCache => F, BuildConfig => Built)]
pub fn build_either(self, config_first: bool) -> Built {
    if config_first {
        self.build_config()
            .build_cache()
            .build_database()
            .build_log()
    } else {
        self.build_database().build_cache().build_config()
    }
}

fn main() {}
