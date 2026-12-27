//! A provider for a component of a dependency that keeps its key private, beside a type of the
//! program with the name of that key.
//!
//! `cgp_test_component_library` exports `Sealer` without `SealerComponent`, so the macro takes the
//! program's own `SealerComponent` for the key, and rustc says that the provider lacks a bound on
//! the real one. No attribute can name that key, so the output says that it is private, as it does
//! without the type.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::Sealer;

pub struct SealerComponent;

#[cgp_impl(new SealByWax)]
impl Sealer {
    fn seal(&self) {}
}

fn main() {}
