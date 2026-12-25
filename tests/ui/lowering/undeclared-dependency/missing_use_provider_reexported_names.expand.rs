#![feature(prelude_import)]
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
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::{Package, WeightProvider, WeightProviderComponent};
impl<__Context__, Inner> WeightProvider<__Context__, u8> for WeighPackaging<Inner> {
    fn weigh(__context__: &__Context__, _item: u8) -> u64 {
        Inner::weigh(__context__, Package)
    }
}
impl<__Context__, Inner> IsProviderFor<WeightProviderComponent, __Context__, (u8)>
for WeighPackaging<Inner> {}
///Provider `WeighPackaging` for [`WeightProvider`].
pub struct WeighPackaging<Inner>(pub ::core::marker::PhantomData<Inner>);
fn main() {}
