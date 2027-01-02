#![feature(prelude_import)]
//! A misspelled `#[use_type]` import from a trait that another crate makes public under a new name
//! alone.
//!
//! `cgp-test-component-library` declares `HasFreightType` and re-exports it as `FreightType`. The
//! `help` renames the type in the import from `FreightType`.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::FreightType;
///The trait for the `no_freight` operation.
pub trait NoFreight: FreightType {
    ///The `no_freight` operation.
    fn no_freight(&self) -> bool;
}
impl<__Context__> NoFreight for __Context__
where
    Self: FreightType,
{
    fn no_freight(&self) -> bool {
        let _freight: Option<<Self as FreightType>::Freigt> = None;
        true
    }
}
fn main() {}
