//! A higher-order provider whose provider trait and argument are public in another crate under new
//! names alone.
//!
//! `cgp-test-component-library` declares `Weigher` and `Parcel` in a private module, and re-exports
//! them as `WeightProvider` and `Package`. The help writes both by the names that this program
//! imports, and `#[use_provider(Inner: WeightProvider<Package>)]` compiles.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
