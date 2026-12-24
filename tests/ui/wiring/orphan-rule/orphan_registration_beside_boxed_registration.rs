//! An orphan registration beside a legal one for a `Box` of a local type keeps rustc's `E0210`.
//!
//! The registration keys `String` into a foreign component's per-type table, and its caret, the
//! `#[cgp_impl]` attribute, is not on the generated impl. So the tool reports it as `[CGP-E022]`
//! only when it is the one candidate of the crate. The orphan rule looks through `Box`, so the impl
//! for `Box<Local>` is legal. The tool does not look through it, counts that impl as a second
//! candidate, and declines the error.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
