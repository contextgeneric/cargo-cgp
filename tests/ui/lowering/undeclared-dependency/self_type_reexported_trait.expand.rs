#![feature(prelude_import)]
//! `Self::Freight` without its import, for an abstract type whose trait is public in another crate
//! under a new name alone.
//!
//! `cgp-test-component-library` declares `HasFreightType` in a private module and re-exports it as
//! `FreightType`. The help writes the name of the declaration, which this program cannot import.
//! `no_imported_freight` has the import that compiles, `#[use_type(FreightType.Freight)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::FreightType;
///The trait for the `no_freight` operation.
pub trait NoFreight {
    ///The `no_freight` operation.
    fn no_freight(&self) -> bool;
}
impl<__Context__> NoFreight for __Context__ {
    fn no_freight(&self) -> bool {
        let _freight: Option<Self::Freight> = None;
        true
    }
}
///The trait for the `no_imported_freight` operation.
pub trait NoImportedFreight: FreightType {
    ///The `no_imported_freight` operation.
    fn no_imported_freight(&self) -> bool;
}
impl<__Context__> NoImportedFreight for __Context__
where
    Self: FreightType,
{
    fn no_imported_freight(&self) -> bool {
        let _freight: Option<<Self as FreightType>::Freight> = None;
        true
    }
}
fn main() {}
