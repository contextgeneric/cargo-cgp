//! Two `#[use_builder]` chains that end in different partial records under one name.
//!
//! One chain builds `config` and `database`, the other `config` and `cache`, so the two chains end
//! in different partial records. The composite's definition compiles. Its call fails with an
//! `E0599` that names a `BuildCache` `Output` bound rather than the diverging chains.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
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
pub fn open_cache(&self) -> Cache {
    Cache
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
#[use_builder(BuildConfig => WithConfig, BuildCache => Built)]
pub fn build_diverging(self, with_database: bool) -> Built {
    if with_database {
        self.build_config().build_database()
    } else {
        self.build_config().build_cache()
    }
}

fn main() {
    use cgp::core::field::traits::HasBuilder;

    let _ = App::builder().build_diverging(true);
}
