//! A builder step called through its trait path before the step that builds the field it reads.
//!
//! `BuildDatabase::build_database(App::builder())` names the step's trait, so rustc's `E0277`
//! names the missing `HasField` for `config`. `cargo-cgp` types `App::builder()` as `App` rather
//! than as its partial record, so its rewrite blames an `UpdateField` bound on `App` for `database`
//! and loses the cause.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: hidden
//@codes: CGP-E003 CGP-E104 CGP-E117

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
    let _ = BuildDatabase::build_database(App::builder());
}
