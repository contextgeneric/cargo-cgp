//! The private key of a dependency's component, reached by each other form of a header and by a
//! macro.
//!
//! No path imports `SealerComponent`. A header that names the trait through its crate keeps rustc's
//! `E0425`, and so do the entries that `wire_sealer!` writes. `Stamper` renames the trait, so its
//! header derives another name. The message there suggests an attribute with `SealerComponent`,
//! which does not resolve either.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070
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
