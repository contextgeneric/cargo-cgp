//! A key that nothing declares, with the name of a component that a dependency keeps to itself.
//!
//! `cgp_test_component_library` exports neither the traits nor the key of its `CacherComponent`, so
//! the program cannot mean that one. The key and the segment of the path therefore read as names
//! that are not declared, and nothing speaks of the dependency.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E044
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
pub use cgp_test_component_library::StampNothing;

pub struct CacheNothing;

pub struct App;

delegate_components! {
    App {
        CacherComponent: CacheNothing,
        @app.CacherComponent: CacheNothing,
    }
}

fn main() {}
