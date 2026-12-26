//! A function over two contexts passes a `Label` of the one to a method of the other. Both sides of
//! the `E0308` are the module type `Label`, and opening it would not make the two contexts one, so
//! the tool must leave the error as it is.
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

pub fn is_blank_label<Shop: HasNameType, Mall: IsBlank>(mall: &Mall, label: Label<Shop>) -> bool {
    mall.is_blank(label)
}

fn main() {}
