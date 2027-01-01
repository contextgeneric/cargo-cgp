//! A builder step called through its trait path, on a builder that another struct holds.
//!
//! The step reads `config`, which the builder in `Setup` does not have yet. rustc's two errors
//! stay. Both name `config`, on the partial record and not on `Setup`, which only holds it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[derive(Clone)]
pub struct Config {
    pub url: String,
}

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub size: usize,
}

#[cgp_fn]
#[builder(size => build_size)]
pub fn size_of_url(&self, #[implicit] config: &Config) -> usize {
    config.url.len()
}

pub struct Setup {
    pub builder: <App as HasBuilder>::Builder,
}

pub fn run(setup: Setup) {
    let _ = BuildSize::build_size(setup.builder);
}

fn main() {}
