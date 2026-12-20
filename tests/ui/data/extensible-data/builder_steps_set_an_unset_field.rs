//! An unset field that a field step and a record step both set, read too early twice.
//!
//! Concern: the step helps of an unset field had fixtures only for field steps, and only for a
//! field that a step's source reads. Handled: a record step whose record holds the field is listed
//! beside the field step. The `UpdateField` cause of a `take_field` lists them too.
//! `build_database` reads `config` before any step sets it, and a `take_field` takes `config` out
//! of an empty builder. `build_config` sets `config`, and so does `build_storage`, whose record
//! `Storage` holds it. The two failures share their root cause, so they coalesce into one block. It
//! leads with ``[CGP-E051] field `config` of `App` is not set ``, with a tree for each call. Both
//! routes name the two steps, so the block keeps the help that names them.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E104 CGP-E119

use cgp::core::field::traits::{FinalizeBuild, HasBuilder, TakeField};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}

pub struct Database {
    pub url: String,
}

#[derive(CgpData)]
pub struct Storage {
    pub config: Config,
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
#[builder(.. => build_storage)]
pub fn open_storage(&self) -> Storage {
    Storage {
        config: Config {
            url: "db://storage".to_owned(),
        },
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
    let _ = App::builder().take_field(PhantomData::<Symbol!("config")>);
}
