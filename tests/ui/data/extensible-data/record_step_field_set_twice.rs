//! A record step that inserts a field that a field step already set.
//!
//! `build_storage` comes from `#[builder(.. => build_storage)]` and inserts every field of
//! `Storage` through `CanBuildFrom`. `build_database` runs first and sets `database`, which
//! `Storage` holds too. The call-site anchor types the receiver as the builder with `database` set,
//! through `build_database`'s trait. The block leads with
//! ``[CGP-E051] field `database` of `App` is already set ``, through `CanBuildFrom<Storage>`. Its
//! help names both steps that set `database`, the field step and the record step, to remove one.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E118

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
