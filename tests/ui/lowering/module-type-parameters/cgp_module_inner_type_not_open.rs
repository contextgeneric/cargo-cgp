//! A `#[cgp_fn]` opens the module type `Shape` and passes its field, a `Label` of the same module,
//! to a function that takes a `Label`. The function does not open `Label`, so the call compares the
//! associated type `HasShapeTypes::Label` with the hidden enum `__Label` behind it. The message
//! must say that `Label` is not open in `is_blank_shape`, and that the fix is
//! `HasShapeTypes.{open Shape, open Label}`. Today, rustc's `E0308` proposes a constraint on
//! `__Label`, a name that the program does not write.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

    pub struct Color {
        pub name: Name,
    }

    pub struct Shape {
        pub label: Label,
        pub color: Color,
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
#[use_type(HasShapeTypes.{open Shape})]
pub fn is_blank_shape(&self, shape: Shape) -> bool {
    self.is_blank(shape.label)
}

fn main() {}
