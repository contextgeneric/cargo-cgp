//! The component of a dependency whose provider trait is public and whose key is not.
//!
//! `cgp_test_component_library` re-exports `Sealer` from a private module without its key, so no
//! path imports `SealerComponent`. The tool finds the component and no import for it. The provider
//! header and the wiring key therefore keep rustc's `E0425`, and the segment of a path reads as a
//! type that is not declared.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E044
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::Sealer;

#[cgp_impl(new SealByWax)]
impl Sealer {
    fn seal(&self) {}
}

pub struct App;

delegate_components! {
    App {
        SealerComponent: SealByWax,
        @app.SealerComponent: SealByWax,
    }
}

fn main() {}
