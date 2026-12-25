//! `#[cgp_builder]` bodies out of order, whose chains leave the outputs of their steps unnamed.
//!
//! The macro names such an output itself, as `__Chain0Step0__`, and the `[CGP-E072]` shows that
//! name. `load_app` starts from an initializer, whose output is the input of the step that it
//! leaves out.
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
#[use_builder(BuildConfig, BuildDatabase => Built)]
pub fn build_hidden(self) -> Built {
    self.build_database().build_config()
}

#[cgp_fn]
#[builder(config => init_config)]
pub fn first_config() -> Config {
    Config
}

#[cgp_builder]
#[finalize]
#[use_builder(InitConfig, BuildDatabase, BuildCache)]
pub fn load_app() -> Self {
    Self::init_config().build_cache().build_database()
}

fn main() {}
