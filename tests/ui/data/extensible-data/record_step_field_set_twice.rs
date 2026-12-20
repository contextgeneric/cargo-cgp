//! A record step that inserts a field that a field step already set.
//!
//! `build_storage` comes from `#[builder(.. => build_storage)]` and inserts every field of
//! `Storage` through `CanBuildFrom`. `build_database` runs first and sets `database`, which
//! `Storage` holds too. The record step's call then fails with rustc's `E0599`. Its note gives the
//! unmet bound as `Struct! { database: Database, cache: Cache }: FieldsBuilder<…>` on the builder
//! with `database` set. The tool keeps rustc's output and only resugars the field list. Nothing
//! says that `database` is set twice.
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
    pub database: Database,
    pub cache: Cache,
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self) -> Database {
    Database {
        url: "db://main".to_owned(),
    }
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self) -> Storage {
    Storage {
        database: Database {
            url: "db://storage".to_owned(),
        },
        cache: Cache { capacity: 16 },
    }
}

fn main() {
    let _: App = App::builder()
        .build_database()
        .build_storage()
        .finalize_build();
}
