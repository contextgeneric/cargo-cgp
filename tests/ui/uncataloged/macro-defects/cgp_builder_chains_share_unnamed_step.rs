//! Two `#[use_builder]` chains that share their first step without naming its output.
//!
//! Each chain's unnamed step gets a hidden output of its own, so the impl bounds `Self` by
//! `BuildConfig` twice, with two different outputs, and rustc cannot tell which one the body's
//! `self.build_config()` returns. The definition fails with `E0284` and `E0282` at the attribute,
//! without naming the unnamed step; naming the step in both chains, as `BuildConfig => WithConfig`,
//! makes the chains share it.
//!
//! CGP error class: none yet; a composite whose chains share an unnamed step gets an expansion that
//! does not type-check, outside the catalog.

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

#[cgp_fn]
#[builder(database => build_replica)]
pub fn open_replica(&self) -> Database {
    Database
}

#[cgp_builder]
#[use_builder(BuildConfig, BuildDatabase => Built)]
#[use_builder(BuildConfig, BuildReplica => Built)]
pub fn build_either_way(self, primary: bool) -> Built {
    if primary {
        self.build_config().build_database()
    } else {
        self.build_config().build_replica()
    }
}

fn main() {
    use cgp::core::field::traits::HasBuilder;

    let _ = App::builder().build_either_way(true);
}
