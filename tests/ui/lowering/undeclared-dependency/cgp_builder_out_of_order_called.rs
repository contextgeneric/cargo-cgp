//! A `#[cgp_builder]` body out of order, in a composite that the program calls.
//!
//! The `[CGP-E072]` is the one error. The call resolves, since the chain in the attribute is right.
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

fn main() {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    let _app: App = App::builder().build_backwards().finalize_build();
}
