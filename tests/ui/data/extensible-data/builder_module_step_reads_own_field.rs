//! A `#[cgp_module]` builder step whose module also reads the field the step builds.
//!
//! The module's one blanket impl needs every function's requirements, so `cache_for_config`'s
//! `#[implicit] config` makes the module trait need `config` present, and the `config` step cannot
//! run on an empty partial record. The `E0599` names the module's unmet `HasField` for `config`,
//! and `cargo-cgp` passes it through as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub size: usize,
}

pub struct Cache {
    pub size: usize,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub cache: Cache,
}

#[cgp_module]
pub mod config_setup {
    use super::{Cache, Config};

    #[builder(config => build_default_config)]
    pub fn default_config(&self) -> Config {
        Config { size: 1 }
    }

    #[builder(cache => build_cache)]
    pub fn cache_for_config(&self, #[implicit] config: &Config) -> Cache {
        Cache { size: config.size }
    }
}

fn main() {
    let _: App = App::builder()
        .build_default_config()
        .build_cache()
        .finalize_build();
}
