//! An orphan registration beside legal ones, whose keys the orphan rule takes as local.
//!
//! The rule counts the object of a local trait as local, and looks through references, `Box`, and
//! `Pin`, in the key and in the arguments of the namespace. The tool does the same, so the
//! registration for `String` is its one candidate, and the error gets its `[CGP-E022]`.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).

//@quality: acceptable
//@codes: CGP-E022

use std::pin::Pin;

use cgp::core::component::DefaultImpls1;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;

// MISTAKE: neither `String` nor the table nor the component is of this crate.
#[cgp_impl(new RaisePlain)]
#[default_impl(String in DefaultImpls1<ErrorRaiserComponent>)]
#[use_type(HasErrorType.Error)]
impl ErrorRaiser<String> {
    fn raise_error(error: String) -> Error {
        panic!("{error}")
    }
}

pub struct Local;

pub trait LocalTrait {}

impl DefaultImpls1<ErrorRaiserComponent, ()> for dyn LocalTrait {
    type Delegate = RaisePlain;
}

impl DefaultImpls1<ErrorRaiserComponent, ()> for Pin<Box<Local>> {
    type Delegate = RaisePlain;
}

impl DefaultImpls1<ErrorRaiserComponent, ()> for &'static Box<dyn LocalTrait> {
    type Delegate = RaisePlain;
}

impl<Table> DefaultImpls1<Box<Local>, Table> for u8 {
    type Delegate = RaisePlain;
}

fn main() {}
