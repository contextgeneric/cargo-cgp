//! A builder step called before its field is set, beside a step for another struct's field of
//! that name.
//!
//! `build_database` reads `config` through an `#[implicit]` argument, and `App`'s builder does
//! not hold `config` yet. `build_config` inserts the `Config` that `App` stores. `build_settings`
//! inserts a `config` of type `Settings`, which only `Report` stores. The block leads with
//! `[CGP-E051]` and reads the unset `config` as a missing `HasField` derive on
//! `__PartialApp<IsNothing, IsNothing>`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E111

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}

pub struct Settings {
    pub verbose: bool,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[derive(CgpData)]
pub struct Report {
    pub config: Settings,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config {
        url: "db://main".to_owned(),
    }
}

#[cgp_fn]
#[builder(config => build_settings)]
pub fn default_settings(&self) -> Settings {
    Settings { verbose: false }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: config.url.clone(),
    }
}

fn main() {
    let _: Report = Report::builder().build_settings().finalize_build();
    let _: App = App::builder()
        .build_database()
        .build_config()
        .finalize_build();
}
