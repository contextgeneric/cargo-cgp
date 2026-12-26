//! `Self::Freight` without its import, for an abstract type whose trait is public in another crate
//! under a new name alone.
//!
//! `cgp-test-component-library` declares `HasFreightType` in a private module and re-exports it as
//! `FreightType`, by which this program imports it. The help writes that name, and
//! `no_imported_freight` shows that the import compiles.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::FreightType;

#[cgp_fn]
pub fn no_freight(&self) -> bool {
    let _freight: Option<Self::Freight> = None;
    true
}

#[cgp_fn]
#[use_type(FreightType.Freight)]
pub fn no_imported_freight(&self) -> bool {
    let _freight: Option<Freight> = None;
    true
}

fn main() {}
