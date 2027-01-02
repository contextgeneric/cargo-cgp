//! A builder step called before its field is set, beside a step for another struct's field of that
//! name.
//!
//! `build_database` reads `config` through an `#[implicit]` argument, and `App`'s builder does not
//! hold `config` yet. `build_config` inserts the `Config` that `App` stores. `build_settings`
//! inserts a `config` of type `Settings`, which only `Report` stores. The block leads with
//! ``[CGP-E051] field `config` of `App` is not set ``. Its help names `build_config` alone.
//! `build_settings` sets a `config` of another type, and `build_backup` sets another field of type
//! `Config`. `init_config` sets `config`, but it starts a build and cannot run on a builder.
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

pub struct Settings {
    pub verbose: bool,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub backup: Config,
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
#[builder(backup => build_backup)]
pub fn default_backup(&self) -> Config {
    Config {
        url: "db://backup".to_owned(),
    }
}

#[cgp_fn]
#[builder(config => init_config)]
pub fn parse_config(url: &str) -> Config {
    Config {
        url: url.to_owned(),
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
    let _: App = App::init_config("db://main")
        .build_backup()
        .build_database()
        .finalize_build();
    let _: App = App::builder()
        .build_database()
        .build_config()
        .build_backup()
        .finalize_build();
}
