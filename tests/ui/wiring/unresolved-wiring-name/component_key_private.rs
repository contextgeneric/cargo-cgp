//! The component of a dependency whose provider trait is public and whose key is not.
//!
//! `cgp_test_component_library` re-exports `Sealer` from a private module without its key, so no
//! path imports `SealerComponent`. The provider header, the wiring key, and the segment of a path
//! each say that the component is private, and the help names the crate that has to export it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041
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
