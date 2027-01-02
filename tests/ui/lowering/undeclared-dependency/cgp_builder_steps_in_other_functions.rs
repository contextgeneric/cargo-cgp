//! Builder steps called on the type parameters of other functions, one of them nested in a
//! `#[cgp_builder]` body.
//!
//! The chain of the composite says nothing of these parameters, so the tool keeps rustc's `E0599`
//! for both functions, whose suggestions write the bound.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_nested(self) -> Built {
    fn run<Builder>(builder: Builder) {
        builder.build_database();
    }
    run(());
    self.build_config().build_database()
}

pub fn open<Builder>(builder: Builder) {
    builder.build_database();
}

fn main() {}
