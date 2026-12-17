//! A builder step whose source function needs a component the record does not wire.
//!
//! The partial record forwards every component to `App`, whose table lacks `AuditorComponent`, so
//! the step's method does not apply. The `E0599` names `App`'s unmet `IsProviderFor` for
//! `AuditorComponent`, and `cargo-cgp` passes it through as rustc wrote it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: usability
//@codes: none

use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub struct Cache {
    pub size: usize,
}

#[derive(CgpData)]
pub struct App {
    pub cache: Cache,
}

#[cgp_component(Auditor)]
pub trait CanAudit {
    fn audit(&self) -> usize;
}

#[cgp_fn]
#[uses(CanAudit)]
#[builder(cache => build_audited_cache)]
pub fn make_audited_cache(&self) -> Cache {
    Cache { size: self.audit() }
}

fn main() {
    let _: App = App::builder().build_audited_cache().finalize_build();
}
