//! A `#[cgp_fn]` imports the module type `Label` plain and puts it into the open struct `Shape`,
//! whose field has the type. The plain import keeps `Label` opaque, so rustc's `E0308` expects the
//! hidden enum `__Label` and finds the associated type, the other way round than for a call.
//! `[CGP-E073]` must say that `Label` is not open there, and the `help` must open it.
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

    pub struct Shape {
        pub label: Label,
    }
}

#[cgp_fn]
#[use_type(HasShapeTypes.{Label, open Shape})]
pub fn shape_of(&self, label: Label) -> Shape {
    Shape { label }
}

fn main() {}
