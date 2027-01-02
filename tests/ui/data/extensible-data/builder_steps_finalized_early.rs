//! A chain of builder steps finalized before every field is built.
//!
//! The chain builds `config` and never `database`, so the partial record lacks a `finalize_build`
//! method. The data-call anchor types `App::builder().build_config()` through the step's trait in
//! scope, as the builder with `config` set. The block leads with
//! ``[CGP-E050] field `database` of `App` is not set ``. Its help names `build_database` to run
//! before `finalize_build`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config {
        url: "db://main".to_owned(),
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: config.url.clone(),
    }
}

fn main() {
    let _: App = App::builder().build_config().finalize_build();
}
