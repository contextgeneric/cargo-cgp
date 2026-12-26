//! A `#[cgp_impl]` provider opens the module type `Shape` and passes on two of its fields, a
//! `Label` and a `Color` of the same module, without opening either type. Each call gives an
//! `E0308` of its own. The messages must name `Label` in one and `Color` in the other, and the fix,
//! `HasShapeTypes.{open Shape, open Label, open Color}`. Today, each one names the hidden type
//! `__Label` or `__Color` instead.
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
#[use_type(HasShapeTypes.{open Color}, HasNameType.Name)]
pub fn color_name(&self, color: Color) -> Name {
    color.name
}

#[cgp_component(ShapeDescriber)]
#[use_type(HasShapeTypes.Shape, HasNameType.Name)]
pub trait CanDescribeShape {
    fn describe_shape(&self, shape: Shape) -> (bool, Name);
}

#[cgp_impl(new DescribeByParts)]
#[uses(IsBlank, ColorName)]
#[use_type(HasShapeTypes.{open Shape}, HasNameType.Name)]
impl ShapeDescriber {
    fn describe_shape(&self, shape: Shape) -> (bool, Name) {
        let blank = self.is_blank(shape.label);
        let name = self.color_name(shape.color);
        (blank, name)
    }
}

fn main() {}
