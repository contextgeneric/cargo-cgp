//! A `#[cgp_module]` builder step whose module also reads the field the step builds.
//!
//! The module's one blanket impl needs every function's requirements. `cache_for_config`'s
//! `#[implicit] config` therefore makes the module trait need `config` present, so the `config`
//! step cannot run on an empty partial record. The call-site anchor types `App::builder()` as the
//! partial record and walks the step on it. The block leads with `[CGP-E051]` and reads the unset
//! `config` as a missing `HasField` derive on `__PartialApp<IsNothing, IsNothing>`. Its help to
//! derive `HasField` on the partial record names no fix the program can make, since the field is
//! only unset.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E051 CGP-E104 CGP-E111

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
