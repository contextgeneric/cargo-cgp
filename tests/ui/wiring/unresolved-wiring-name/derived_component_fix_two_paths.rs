//! The attribute that `[CGP-E070]` gives when two public paths reach the component.
//!
//! The header names `cgp_test_crate_a`'s `Greeter` under another name, and the module does not
//! import the component. `cgp_test_component_library` re-exports the component, so the path in the
//! `help` is one choice of two.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070
//@aux-build: cgp-test-crate-a
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library as _;
use cgp_test_crate_a::Greeter as G;

#[cgp_impl(new GreetHello)]
impl G {
    fn greet(&self) -> String {
        "Hello".to_owned()
    }
}

fn main() {}
