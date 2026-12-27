//! A `#[cgp_builder]` body that calls a method its own `where` clause bounds an output by.
//!
//! The composite's `where` clause bounds `WithConfig` by `ConfigName`, a `#[cgp_fn]` trait that is
//! not a builder step. The body calls `config_name` on `self`, which the composite's generic
//! context does not implement. rustc reports it at the definition. `WithConfig` is the output of
//! `build_config`, but `config_name` is not a step of the chain. `cargo-cgp` therefore keeps
//! rustc's error rather than reading it as `[CGP-E072]`. It drops rustc's help, which restricts
//! `__Context__` by `ConfigName` in the attribute.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[derive(Clone)]
pub struct Config;

pub struct Database;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
pub fn config_name(&self, #[implicit] config: &Config) -> String {
    let _ = config;
    String::new()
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
pub fn build_named(self) -> Built
where
    WithConfig: ConfigName,
{
    let _ = self.config_name();
    self.build_config().build_database()
}

fn main() {}
