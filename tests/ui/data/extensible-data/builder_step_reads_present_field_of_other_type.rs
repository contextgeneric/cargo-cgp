//! A builder step that reads a field an earlier step set, with another type than the step reads.
//!
//! `build_config` sets `config` as `Settings`, and `connect_database` reads
//! `#[implicit] config: &Config`. The field is already set for `build_database`, so its marker is
//! `IsPresent`. The call-site anchor types the receiver as the builder with `config` set, through
//! `build_config`'s trait. The block leads with `[CGP-E051]` and the field-type mismatch
//! `[CGP-E112]`. It writes the field's type unnormalized, as
//! `<IsPresent as MapType>::Map<Settings>`, against the `Config` required.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E112

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}

pub struct Settings {
    pub url: String,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Settings,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_settings(&self) -> Settings {
    Settings {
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
        .build_config()
        .build_database()
        .finalize_build();
}
