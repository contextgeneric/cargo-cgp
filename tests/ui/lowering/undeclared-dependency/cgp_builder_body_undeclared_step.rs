//! A `#[cgp_builder]` body that calls a step its chain does not declare.
//!
//! The chain declares `BuildConfig` alone, so the impl does not bound any type by `BuildDatabase`.
//! The body calls `build_database` on the output of `build_config`, and rustc reports it at the
//! definition. `cargo-cgp` keeps rustc's error and its help, which writes the bound into the
//! `#[use_builder]` chain.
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
#[use_builder(BuildConfig => Built)]
pub fn build_partly(self) -> Built {
    self.build_config().build_database()
}

fn main() {}
