//! `#[use_type]` imports of `Weight` from a trait with two associated types of other names, and
//! from one without any.
//!
//! Nothing says which associated type is meant, so the tool adds no help. rustc's `E0576` names
//! neither the import nor the types that the trait declares.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub trait HasTypes {
    type Scalar;
    type Unit;
}

pub trait HasNothing {
    fn nothing(&self);
}

#[cgp_fn]
#[use_type(HasTypes.Weight)]
pub fn get_weight(&self) -> Weight {
    todo!()
}

#[cgp_fn]
#[use_type(HasNothing.Weight)]
pub fn get_nothing(&self) -> Weight {
    todo!()
}

fn main() {}
