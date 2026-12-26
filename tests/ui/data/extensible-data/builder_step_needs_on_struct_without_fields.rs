//! A builder step with needs of its own, called on the builder of a struct without fields.
//!
//! `build_report` sets a field that `App` does not declare. The function behind it audits through a
//! component that `App` does not wire, and reads a field that `App` lacks. The block names the
//! generated type `__PartialApp`, and says that `App` is not a provider where it lacks the wiring.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E051 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E115 CGP-E117

use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;

#[cgp_component(Auditor)]
pub trait CanAudit {
    fn audit(&self, message: &str);
}

#[derive(CgpData)]
pub struct App;

#[cgp_fn]
#[uses(CanAudit)]
#[builder(report => build_report)]
pub fn write_report(&self, #[implicit] name: &str) -> String {
    self.audit(name);
    name.to_owned()
}

fn main() {
    let _ = App::builder().build_report();
}
