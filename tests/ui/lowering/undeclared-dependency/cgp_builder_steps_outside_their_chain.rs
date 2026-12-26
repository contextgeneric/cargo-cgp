//! `#[cgp_builder]` bodies that call a step where no chain leads to it.
//!
//! `build_either` calls a step of the second chain within the first one. `build_past_the_end` calls
//! it after the last step, whose output both chains share. `build_beside` calls a step on a
//! parameter that is in no chain, and `build_through_its_output` through the type that the step
//! gives. No other call can come before these, and none has run twice. So the tool keeps rustc's
//! errors, whose helps add bounds and never say that the chain has the step elsewhere.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
#[use_builder(BuildCache => WithCache, BuildLog => Built)]
pub fn build_either(self, config_first: bool) -> Built {
    if config_first {
        self.build_config().build_log()
    } else {
        self.build_cache().build_log()
    }
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
#[use_builder(BuildCache => WithCache, BuildLog => Built)]
pub fn build_past_the_end(self, config_first: bool) -> Built {
    if config_first {
        self.build_config().build_database().build_log()
    } else {
        self.build_cache().build_log()
    }
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_beside<Extra>(self, extra: Extra) -> Built {
    extra.build_database();
    self.build_config().build_database()
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_through_its_output(self) -> Built {
    WithConfig::build_config(self).build_database()
}

fn main() {}
