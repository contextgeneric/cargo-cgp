//! A provider header that names its provider trait through the root of a crate that re-exports the
//! trait alone.
//!
//! The key is public in the crate's module `mints`. rustc calls the root of a crate by the crate's
//! name, "in crate", where another module is "in module". The tool reports the header like one
//! through any other module, with the trait's path beside its key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041
//@aux-build: cgp-test-component-library

use cgp::prelude::*;

#[cgp_impl(new MintGold)]
impl cgp_test_component_library::Minter {
    fn mint(&self) -> u64 {
        1
    }
}

fn main() {}
