//! A builder step whose source reads a non-`Copy` field through a bare owned `#[implicit]`.
//!
//! `connect_database` reads `#[implicit] config: Config`, which reads through `CopyField` and needs
//! `Config: Copy`, and `Config` holds a `String`. Calling `build_database` fails with rustc's
//! `E0599`, whose list of unmet bounds includes `Config: Copy`, with rustc's suggestion to derive
//! `Copy` on `Config`, which cannot compile for a struct with a `String` field. The tool keeps
//! rustc's error, suggestion included, and writes its field tags as `Symbol!`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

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
pub fn connect_database(&self, #[implicit] config: Config) -> Database {
    Database { url: config.url }
}

fn main() {
    let _: App = App::builder()
        .build_config()
        .build_database()
        .finalize_build();
}
