//! A `#[cgp_builder]` body that repeats the first step of its chain, beside a bound of its own
//! whose step gives `Self`.
//!
//! The `where` clause names `Self` as the output of `build_database` on `Extra`, which is in no
//! chain. The tool passes that bound, and keeps rustc's error on the second call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub struct Config;

pub struct Database;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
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

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_both<Extra>(self, _extra: Extra) -> Built
where
    Extra: BuildDatabase<Output = Self>,
{
    let with_config = self.build_config();
    with_config.build_config()
}

fn main() {}
