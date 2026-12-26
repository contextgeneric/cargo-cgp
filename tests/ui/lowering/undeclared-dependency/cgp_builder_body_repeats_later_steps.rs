//! `#[cgp_builder]` bodies that call a step of their chain a second time, later than its first one.
//!
//! The second call is the mistake in each body. No step of the chain leads to it again, so the tool
//! keeps rustc's errors, whose helps bound the output in the chain and cannot fix a body.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
