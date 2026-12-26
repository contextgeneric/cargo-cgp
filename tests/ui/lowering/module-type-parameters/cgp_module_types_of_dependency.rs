//! The types of a module in another crate, used in the two wrong ways: a `#[cgp_fn]` passes on a
//! `Badge` of the open struct `Lanyard` without opening it, and plain code names the struct `Badge`
//! without its context. The messages must read as for a module of the program: `[CGP-E073]` with
//! `open Badge`, and `[CGP-E074]` with `Badge::<App>`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E073 CGP-E074
//@aux-build: cgp-test-component-library

use cgp::prelude::*;
use cgp_test_component_library::badges::{
    Badge, CodeTypeProviderComponent, HasBadgeTypes, HasCodeType, Lanyard, ReadBadge,
};

#[cgp_fn]
#[uses(ReadBadge)]
#[use_type(HasBadgeTypes.{open Lanyard}, HasCodeType.Code)]
pub fn lanyard_code(&self, lanyard: Lanyard) -> Code {
    self.read_badge(lanyard.badge)
}

pub struct App;

delegate_components! {
    App {
        CodeTypeProviderComponent: UseType<u64>,
    }
}

pub fn renew(badge: &Badge<App>) -> Badge<App> {
    let renewed = Badge {
        code: badge.code + 1,
    };
    renewed
}

fn main() {}
