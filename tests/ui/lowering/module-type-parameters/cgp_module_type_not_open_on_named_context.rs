//! A `#[cgp_impl]` whose header names its context, `Shop`, passes on a `Label` of the open struct
//! `Shape` without opening it. rustc's `E0308` has `Shop` in both types, where a header without the
//! name gives `__Context__`. `[CGP-E073]` must read the same for either.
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

#[cgp_component(ShapeChecker)]
#[use_type(HasShapeTypes.Shape)]
pub trait CanCheckShape {
    fn has_blank_label(&self, shape: Shape) -> bool;
}

#[cgp_impl(new CheckLabel)]
#[uses(IsBlank)]
#[use_type(HasShapeTypes.{open Shape})]
impl<Shop> ShapeChecker for Shop {
    fn has_blank_label(&self, shape: Shape) -> bool {
        self.is_blank(shape.label)
    }
}

fn main() {}
