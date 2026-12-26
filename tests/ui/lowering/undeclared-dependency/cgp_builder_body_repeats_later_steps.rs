//! `#[cgp_builder]` bodies that call a later step of their chain twice.
//!
//! The second call is the mistake in each body. The tool reads the repeated step as one that runs
//! too early, so the `[CGP-E072]` says to call the step before it first, which the body has done. A
//! repeated first step whose output is two calls back keeps rustc's error.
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
#[use_builder(BuildConfig => WithConfig, BuildDatabase => WithDatabase, BuildCache => Built)]
pub fn repeat_middle(self) -> Built {
    self.build_config()
        .build_database()
        .build_database()
        .build_cache()
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => WithDatabase, BuildCache => Built)]
pub fn repeat_last(self) -> Built {
    self.build_config()
        .build_database()
        .build_cache()
        .build_cache()
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => WithDatabase, BuildCache => Built)]
pub fn repeat_first_later(self) -> Built {
    self.build_config()
        .build_database()
        .build_config()
        .build_cache()
}

fn main() {}
