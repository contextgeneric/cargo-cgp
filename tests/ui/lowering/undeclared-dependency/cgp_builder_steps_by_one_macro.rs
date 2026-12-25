//! Two `#[cgp_builder]` bodies that run a step too early through one macro of the program.
//!
//! Both calls stand at one place, in the macro's definition, and the tool reads the last of them.
//! So the error in `build_after_config` names `build_cache`, a step of the other composite's chain.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E072
//@varies-under-threads: two errors at one place differ only in the macro call that wrote them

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

macro_rules! open {
    ($builder:expr) => {
        $builder.build_database()
    };
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_after_config(self) -> Built {
    open!(self).build_config()
}

#[cgp_builder]
#[use_builder(BuildCache => WithCache, BuildDatabase => Built)]
pub fn build_after_cache(self) -> Built {
    open!(self).build_cache()
}

fn main() {}
