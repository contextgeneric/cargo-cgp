//! A `#[cgp_builder]` body that calls its declared steps out of order.
//!
//! The chain declares `BuildConfig` then `BuildDatabase`, so the impl bounds `Self` by
//! `BuildConfig` and its output `WithConfig` by `BuildDatabase`. The body calls `build_database`
//! on `self` first, which the composite's generic context does not implement. rustc reports it at
//! the definition and names only the type parameter. `cargo-cgp` reads it as `[CGP-E072]`: the
//! step runs on `WithConfig`, the output of `build_config` in the chain. Its help says to call
//! `build_config` first.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E072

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
