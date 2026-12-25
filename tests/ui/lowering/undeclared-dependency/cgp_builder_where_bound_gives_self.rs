//! A `#[cgp_builder]` body that repeats the first step of its chain, beside a bound of its own
//! whose step gives `Self`.
//!
//! The chain runs `build_config` on `Self`, which none of its steps gives, so
//! `cgp_builder_body_repeats_a_step` keeps rustc's error. Here the `where` clause names `Self` as
//! the output of `build_database` on `Extra`. The `[CGP-E072]` therefore says that `build_config`
//! runs on `__Context__`, the output of `build_database`, and its help says to call that step
//! first. The mistake is the second call.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E072

use cgp::prelude::*;

pub struct Config;

pub struct Database;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[builder(config => build_config)]
pub fn default_config(&self) -> Config {
    Config
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn open_database(&self) -> Database {
    Database
}

#[cgp_builder]
#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)]
pub fn build_both<Extra>(self, _extra: Extra) -> Built
where
    Extra: BuildDatabase<Output = Self>,
{
    let with_config = self.build_config();
    with_config.build_config()
}

fn main() {}
