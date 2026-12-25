//! Two builder steps that build the same field.
//!
//! `build_config` and `build_other_config` both insert `config`. `BuildField` takes a field only
//! while it is unset, so the second step's method does not apply to the partial record. The
//! call-site anchor types the receiver as the builder with `config` set, through `build_config`'s
//! trait. The block leads with ``[CGP-E051] field `config` of `App` is already set ``, through
//! `BuildOtherConfig` and its `BuildField`. Its help names both steps that set `config`, to remove
//! one.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E118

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

#[cgp_fn]
#[builder(config => build_other_config)]
pub fn other_config(&self) -> Config {
    Config {
        url: "db://other".to_owned(),
    }
}

fn main() {
    let _: App = App::builder()
        .build_config()
        .build_other_config()
        .build_database()
        .finalize_build();
}
