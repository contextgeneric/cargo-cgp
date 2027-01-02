//! `#[cgp_builder]` bodies that call a step of their chain a second time, later than its first one.
//!
//! `repeat_middle` repeats the second step at once, and `repeat_last` the last one.
//! `repeat_first_later` runs another step in between. Each `[CGP-E072]` says that the step has run,
//! and its help removes the second call.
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
