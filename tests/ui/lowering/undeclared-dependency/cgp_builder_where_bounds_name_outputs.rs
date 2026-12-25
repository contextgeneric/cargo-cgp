//! `#[cgp_builder]` bodies out of order, whose own `where` clauses name the outputs of their
//! chains.
//!
//! `build_with_maker` binds the `Output` of a trait that is no builder step, which the tool passes
//! over for `build_config`. `build_with_bound` bounds its last output by the called step. That
//! bound comes before the chain's in the impl, so the `[CGP-E072]` says that `build_database` runs
//! on its own output, and its help says to call it first.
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

pub trait MakesConfig {
    type Output;
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_with_maker<Maker>(self, _maker: Maker) -> Built
where
    Maker: MakesConfig<Output = WithConfig>,
{
    self.build_database().build_config()
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_with_bound(self) -> Built
where
    Built: BuildDatabase,
{
    self.build_database().build_config()
}

fn main() {}
