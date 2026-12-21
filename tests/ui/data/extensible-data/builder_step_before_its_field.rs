//! A builder step called before the step that builds the field it reads.
//!
//! `build_database` runs `connect_database`, which reads `config` through an `#[implicit]`
//! argument. The partial record's `config` is not built yet. The call-site anchor types
//! `App::builder()` as the partial record and walks `BuildDatabase` on it. The block leads with
//! ``[CGP-E051] field `config` of `App` is not set ``. Its help names the step that sets `config`,
//! `build_config`, to run first.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E119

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
    let _: App = App::builder()
        .build_database()
        .build_config()
        .finalize_build();
}
