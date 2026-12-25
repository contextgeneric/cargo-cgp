//! A provider without the two requirements of a component of another crate, which makes the
//! provider trait and both required traits public under new names alone.
//!
//! `cgp-test-component-library` declares `Shipper`, `HasLabel`, and `HasFreightType` in a private
//! module, and re-exports them as `ShippingProvider`, `Labelled`, and `FreightType`. The message
//! writes the requirements by their public names, which `#[uses]` and `#[use_type]` can name, and
//! the provider trait by the name of its declaration.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E036
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::{ShippingProvider, ShippingProviderComponent};

#[cgp_impl(new ShipNothing)]
impl ShippingProvider {
    fn ship(&self) -> u64 {
        0
    }
}

fn main() {}
