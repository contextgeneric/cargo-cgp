//! A `#[cgp_builder]` body that calls its declared steps out of order.
//!
//! The chain declares `BuildConfig` then `BuildDatabase`, so the impl bounds `Self` by
//! `BuildConfig` alone. The body calls `build_database` on `self` first, which the composite's
//! generic context does not implement. rustc reports it at the definition. Its help suggests a
//! bound on the context rather than the declared order, and `cargo-cgp` drops that help, which
//! points into the attribute.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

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
pub fn build_backwards(self) -> Built {
    self.build_database().build_config()
}

fn main() {}
