//! The fix `[CGP-E070]` offers when it also imports the component and two public paths reach it.
//!
//! The header names `cgp_test_crate_a`'s `Greeter` under another name, and the module does not
//! import the component. `cgp_test_component_library` re-exports the component, so the fix's `use`
//! line is one choice of two and the fix is only maybe correct, although the component takes no
//! parameters.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070
//@json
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
