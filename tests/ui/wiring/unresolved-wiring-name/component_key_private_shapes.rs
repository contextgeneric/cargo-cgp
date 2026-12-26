//! The private key of a dependency's component, reached by each other form of a header and by a
//! macro.
//!
//! No path imports `SealerComponent`, so each error says that the component is private: on the
//! headers that name the trait through its crate, on the entries that `wire_sealer!` writes, once
//! for both, and on the header of `Stamper`. That one renames the trait and derives another name,
//! but an attribute that names the key would not resolve either.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library as library;
use cgp_test_component_library::Sealer as Stamper;

pub struct SealByWax;

#[cgp_impl(SealByWax)]
impl library::Sealer {
    fn seal(&self) {}
}

#[cgp_new_provider]
impl<Context> cgp_test_component_library::Sealer<Context> for SealByInk {
    fn seal(_context: &Context) {}
}

#[cgp_impl(new SealByStamp)]
impl Stamper {
    fn seal(&self) {}
}

pub struct Letter;

pub struct Parcel;

macro_rules! wire_sealer {
    ($($context:ident)*) => {
        $(delegate_components! { $context { SealerComponent: SealByWax } })*
    };
}

wire_sealer!(Letter Parcel);

fn main() {}
