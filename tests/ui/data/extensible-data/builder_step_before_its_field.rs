//! A builder step called before the step that builds the field it reads.
//!
//! `build_database` runs `connect_database`, which reads `config` through an `#[implicit]`
//! argument. The partial record's `config` is not built yet. The call-site anchor types
//! `App::builder()` as the partial record and walks `BuildDatabase` on it. The block leads with
//! `[CGP-E003]` and reads the unset `config` as a missing `HasField` derive on
//! `__PartialApp<IsNothing, IsNothing>`. Its help to derive `HasField` on the partial record names
//! no fix the program can make, since the field is only unset.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E003 CGP-E104 CGP-E111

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
