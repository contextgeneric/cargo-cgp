//! An orphan registration beside a legal one for a `Box` of a local type.
//!
//! The registration keys `String` into a foreign component's per-type table, and its caret, the
//! `#[cgp_impl]` attribute, is not on the generated impl. So the tool reports it only when it is
//! the one candidate of the crate. The orphan rule looks through `Box`, so the impl for
//! `Box<Local>` is legal and no candidate, and the error gets its `[CGP-E022]`.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).

//@quality: acceptable
//@codes: CGP-E022

use cgp::core::component::DefaultImpls1;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;

#[cgp_impl(new RaisePlain)]
#[default_impl(String in DefaultImpls1<ErrorRaiserComponent>)]
#[use_type(HasErrorType.Error)]
impl ErrorRaiser<String> {
    fn raise_error(error: String) -> Error {
        panic!("{error}")
    }
}

pub struct Local;

impl DefaultImpls1<ErrorRaiserComponent, ()> for Box<Local> {
    type Delegate = RaisePlain;
}

fn main() {}
