//! `#[cgp_builder]` bodies out of order in an `async` composite, and with steps that can fail or
//! that take a type.
//!
//! The tool finds the impl around an `async` body, and passes over the bounds that `#[use_type]`
//! adds to each output. Each `[CGP-E072]` names the first step of its chain.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[builder(config => build_checked_config)]
pub fn checked_config(&self) -> Result<Config, Error> {
    Ok(Config)
}

#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(BuildCheckedConfig => WithConfig, BuildDatabase => Built)]
pub fn build_checked(self) -> Result<Built, Error> {
    self.build_database().build_checked_config()
}

#[cgp_fn]
#[builder(config => build_config_for)]
pub fn config_for<Key>(&self, _key: Key) -> Config {
    Config
}

#[cgp_builder]
#[use_builder(BuildConfigFor<Key> => WithConfig, BuildDatabase => Built)]
pub fn build_for<Key>(self, key: Key) -> Built {
    self.build_database().build_config_for(key)
}

#[cgp_builder]
#[async_trait]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub async fn build_async(self) -> Built {
    self.build_database().build_config()
}

fn main() {}
