//! A record step whose record holds a field that the target context lacks.
//!
//! `Storage` holds `database` and `logger`, and `App` holds only `database`. `build_storage`
//! inserts every field of `Storage`, so the call fails with rustc's `E0599`. Its note gives the
//! unmet bound as `Struct! { logger: Logger }: FieldsBuilder<…>`, the fields left after `database`.
//! The tool keeps rustc's output and only resugars its types. Nothing says that `App` has no
//! `logger` field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub struct Database {
    pub url: String,
}

pub struct Logger {
    pub level: u8,
}

#[derive(CgpData)]
pub struct Storage {
    pub database: Database,
    pub logger: Logger,
}

#[derive(CgpData)]
pub struct App {
    pub database: Database,
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self) -> Storage {
    Storage {
        database: Database {
            url: "db://main".to_owned(),
        },
        logger: Logger { level: 1 },
    }
}

fn main() {
    let _: App = App::builder().build_storage().finalize_build();
}
