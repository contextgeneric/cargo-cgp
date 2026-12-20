//! A record step whose source reads a field that no earlier step built.
//!
//! `open_storage` reads `#[implicit] config: &Config`, and `build_storage` runs before
//! `build_config`. The record step's bounds include `HasField<Symbol!("config")>` on the builder
//! with no field set, so its call fails with rustc's `E0599`. A note names that unmet `HasField`
//! bound at `open_storage`, beside the unmet `FieldsBuilder` bounds of the step's references. The
//! tool keeps rustc's output and only resugars its types. Nothing says that `config` is not built
//! yet.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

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
