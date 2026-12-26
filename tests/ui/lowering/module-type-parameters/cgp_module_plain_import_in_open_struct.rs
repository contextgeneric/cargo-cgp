//! A `#[cgp_fn]` imports the module type `Label` plain and puts it into the open struct `Shape`,
//! whose field has the type. The plain import keeps `Label` opaque, so the hidden enum `__Label` is
//! expected here, and the associated type is found, the other way round than for a call. The
//! message must say that `Label` is not open in `shape_of`, and that the fix is `open Label` in the
//! import that is there. Today, rustc's `E0308` proposes a constraint on `__Label`.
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
