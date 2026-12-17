//! A builder step called before the step that builds the field it reads.
//!
//! `build_database` runs `connect_database`, which reads `config` through an `#[implicit]`
//! argument, on a partial record whose `config` is not built yet. The method call is an `E0599`
//! whose note names the unmet `HasField` for `config` among the step's other bounds, and
//! `cargo-cgp` passes it through as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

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
