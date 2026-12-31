//! A `#[cgp_fn]` fixes the abstract type `Name` to `String` and does not open the module type
//! `Label`. The enum behind it reads `Label<String>` then, which names no context, and the same
//! text comes from a value of another context. The tool cannot tell the two apart, so rustc's
//! `E0308` stays, with its constraint on that enum. The fix is
//! `HasShapeTypes.{open Shape, open Label}`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: local
//@codes: none

use cgp::prelude::*;
#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_module(HasShapeTypes)]
#[use_type(HasNameType.Name)]
pub mod shape_types {
    use super::HasNameType;

    pub enum Label {
        Named(Name),
        Blank,
    }

    pub struct Shape {
        pub label: Label,
    }
}

#[cgp_fn]
#[use_type(HasShapeTypes.{open Label})]
pub fn is_blank(&self, label: Label) -> bool {
    match label {
        Label::Blank => true,
        Label::Named(_) => false,
    }
}

#[cgp_fn]
#[uses(IsBlank)]
#[use_type(HasNameType.{Name = String}, HasShapeTypes.{open Shape})]
pub fn is_blank_shape(&self, shape: Shape) -> bool {
    self.is_blank(shape.label)
}

fn main() {}
