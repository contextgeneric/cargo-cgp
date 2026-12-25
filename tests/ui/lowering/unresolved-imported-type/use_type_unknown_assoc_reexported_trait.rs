//! A misspelled `#[use_type]` import from a trait that another crate makes public under a new name
//! alone.
//!
//! `cgp-test-component-library` declares `HasFreightType` and re-exports it as `FreightType`, which
//! rustc's message names. The tool looks for a trait declared by that name and finds none, so it
//! leaves rustc's help, which respells the use and leaves the import wrong.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::FreightType;

#[cgp_fn]
#[use_type(FreightType.Freigt)]
pub fn no_freight(&self) -> bool {
    let _freight: Option<Freigt> = None;
    true
}

fn main() {}
