//! A hand-written impl with a composite's shape that calls its steps out of order.
//!
//! The impl bounds `Self` by `BuildConfig` and its output `WithConfig` by `BuildDatabase`, as a
//! `#[cgp_builder]` impl would. The body calls `build_database` on `self` first. A CGP macro did
//! not write the impl, so a `#[use_builder]` chain does not declare the order. The fix is an
//! ordinary bound, and the `E0599` keeps rustc's headline rather than reading as `[CGP-E072]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: none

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

pub trait BuildBackwards {
    type Output;

    fn build_backwards(self) -> Self::Output;
}

impl<Context, WithConfig, Built> BuildBackwards for Context
where
    Context: BuildConfig<Output = WithConfig>,
    WithConfig: BuildDatabase<Output = Built>,
{
    type Output = Built;

    fn build_backwards(self) -> Built {
        self.build_database().build_config()
    }
}

fn main() {}
