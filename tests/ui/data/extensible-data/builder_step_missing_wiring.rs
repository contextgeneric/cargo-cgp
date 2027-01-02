//! A builder step whose source function needs a component the record does not wire.
//!
//! The partial record forwards every component to `App`. `App`'s table lacks `AuditorComponent`, so
//! the step's method does not apply. The call-site anchor types `App::builder()` as the partial
//! record and walks the step on it. The tree reaches `CanAudit` on the builder of `App`, named in
//! words, whose lookup forwards to `App`. The walk then continues with `App` as its context. The
//! block leads with ``[CGP-E051] missing wiring for `AuditorComponent` on `App` ``, with the help
//! to wire it.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E051 CGP-E101 CGP-E104 CGP-E113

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
