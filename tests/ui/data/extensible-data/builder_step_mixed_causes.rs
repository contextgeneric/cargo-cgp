//! A builder step whose source fails for two causes of different kinds.
//!
//! `make_cache` reads `config` before any step sets it. It also calls `CanAudit`, which `App` does
//! not wire. The causes differ in kind, so the headline keeps the class sentence with their count.
//! The headline names the step `BuildCache` and the builder of `App` in words, under `[CGP-E051]`.
//! The tree reaches the missing `AuditorComponent` on `App` through the partial record's
//! forwarding. The tree reads the unset `config` as a missing `HasField` derive on
//! `__PartialApp<IsNothing, IsNothing>`. That leaf's help does not name a fix the program can make.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E051 CGP-E101 CGP-E104 CGP-E111 CGP-E113

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

pub struct Config;

pub struct Cache;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub cache: Cache,
}

#[cgp_component(Auditor)]
pub trait CanAudit {
    fn audit(&self);
}

#[cgp_fn]
#[uses(CanAudit)]
#[builder(cache => build_cache)]
pub fn make_cache(&self, #[implicit] config: &Config) -> Cache {
    let _ = config;
    self.audit();
    Cache
}

fn main() {
    let _ = App::builder().build_cache();
}
