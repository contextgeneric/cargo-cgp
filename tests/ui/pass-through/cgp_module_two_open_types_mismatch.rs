//! A `#[cgp_fn]` opens both types of a module that it uses, and passes a `Shape` where a `Label`
//! belongs. Both sides of the `E0308` are structs of the module, `shape_types_types::Shape` and
//! `Label` beside it, and no import is missing, so the tool must leave the error as it is.
//!
//! CGP error class: none; plain Rust the tool passes through.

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
#[use_type(HasShapeTypes.{open Shape, open Label})]
pub fn is_blank_shape(&self, shape: Shape) -> bool {
    self.is_blank(shape)
}

fn main() {}
