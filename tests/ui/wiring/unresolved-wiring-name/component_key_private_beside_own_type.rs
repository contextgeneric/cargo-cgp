//! A provider for a component of a dependency that keeps its key private, beside a type of the
//! program with the name of that key.
//!
//! `cgp_test_component_library` exports `Sealer` without `SealerComponent`, so the macro takes the
//! program's own `SealerComponent` for the key. The headline names `SealerComponent` as the wrong
//! component and as the right one, and the `help` changes nothing. The output should say that the
//! key is private.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::Sealer;

pub struct SealerComponent;

#[cgp_impl(new SealByWax)]
impl Sealer {
    fn seal(&self) {}
}

fn main() {}
