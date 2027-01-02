#![feature(prelude_import)]
//! The attribute that `[CGP-E070]` gives when two public paths reach the component.
//!
//! The header names `cgp_test_crate_a`'s `Greeter` under another name, and the module does not
//! import the component. `cgp_test_component_library` re-exports the component, so the path in the
//! `help` is one choice of two.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library as _;
use cgp_test_crate_a::Greeter as G;
impl<__Context__> G<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) -> String {
        "Hello".to_owned()
    }
}
impl<__Context__> IsProviderFor<GComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`G`].
pub struct GreetHello;
fn main() {}
