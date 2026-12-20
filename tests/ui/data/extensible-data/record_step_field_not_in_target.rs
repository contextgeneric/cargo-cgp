//! A record step whose record holds a field that the target context lacks.
//!
//! `Storage` holds `database` and `logger`, and `App` holds only `database`. `build_storage`
//! inserts every field of `Storage`. The call-site anchor types `App::builder()` as the partial
//! record and walks the step on it. The block leads with
//! ``[CGP-E003] missing field `logger` on `App` ``, through `CanBuildFrom<Storage>` and the
//! `BuildField` for `logger`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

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
