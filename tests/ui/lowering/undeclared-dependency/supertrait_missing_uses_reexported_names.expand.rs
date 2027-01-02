#![feature(prelude_import)]
//! A provider without the two requirements of a component of another crate, which makes the
//! provider trait and both required traits public under new names alone.
//!
//! `cgp-test-component-library` declares `Shipper`, `HasLabel`, and `HasFreightType` in a private
//! module, and re-exports them as `ShippingProvider`, `Labelled`, and `FreightType`. The program
//! imports the provider trait alone, and the message writes it by that name. The requirements have
//! their public names, which `#[uses]` and `#[use_type]` can name once they are imported.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::{ShippingProvider, ShippingProviderComponent};
impl<__Context__> ShippingProvider<__Context__> for ShipNothing {
    fn ship(__context__: &__Context__) -> u64 {
        0
    }
}
impl<__Context__> IsProviderFor<ShippingProviderComponent, __Context__, ()>
for ShipNothing {}
///Provider `ShipNothing` for [`ShippingProvider`].
pub struct ShipNothing;
fn main() {}
