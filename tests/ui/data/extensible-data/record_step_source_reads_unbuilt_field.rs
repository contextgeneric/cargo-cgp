//! A record step whose source reads a field that no earlier step built.
//!
//! `open_storage` reads `#[implicit] config: &Config`, and `build_storage` runs before
//! `build_config`. The call-site anchor types `App::builder()` as the partial record and walks the
//! step on it. The block leads with ``[CGP-E051] field `config` of `App` is not set ``. Its help
//! names `build_config` to run first.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub name: String,
}

pub struct Database {
    pub url: String,
}

pub struct Cache {
    pub capacity: u32,
}

#[derive(CgpData)]
pub struct Storage {
    pub database: Database,
    pub cache: Cache,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config {
        name: "main".to_owned(),
    }
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self, #[implicit] config: &Config) -> Storage {
    Storage {
        database: Database {
            url: format!("db://{}", config.name),
        },
        cache: Cache { capacity: 16 },
    }
}

fn main() {
    let _: App = App::builder()
        .build_storage()
        .build_config()
        .finalize_build();
}
