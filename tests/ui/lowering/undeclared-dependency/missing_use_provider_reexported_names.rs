//! A higher-order provider whose provider trait and argument are public in another crate under new
//! names alone.
//!
//! `cgp-test-component-library` declares `Weigher` and `Parcel` in a private module, and re-exports
//! them as `WeightProvider` and `Package`. The help writes the argument by its public name, and the
//! provider trait by the name of its declaration, which this program cannot import. The fix is
//! `#[use_provider(Inner: WeightProvider<Package>)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E031
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::{Package, WeightProvider, WeightProviderComponent};

#[cgp_impl(new WeighPackaging<Inner>)]
impl<Inner> WeightProvider<u8> {
    fn weigh(&self, _item: u8) -> u64 {
        Inner::weigh(self, Package)
    }
}

fn main() {}
