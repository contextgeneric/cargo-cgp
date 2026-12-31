//! A `#[cgp_fn]` opens the module type `Shape` and passes its field, a `Label` of the same module,
//! to a function that takes a `Label`. The function does not open `Label`, so rustc's `E0308` sets
//! the associated type `HasShapeTypes::Label` against the enum behind it, which the macro
//! puts into a module of its own. `[CGP-E073]` must say that `Label` is not open there, and the
//! `help` must open it. The path of that module, which the program does not write, must not appear.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E073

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
