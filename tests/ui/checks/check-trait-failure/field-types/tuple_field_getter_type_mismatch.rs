//! A getter wired to a tuple field of another type.
//!
//! `Pair` wires `HasAge` to its first field through `UseField<Index<0>>`. The getter returns a
//! `u64`, and the field is a `u32`. The tool names the field by its position, with both types.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use cgp::core::field::impls::UseField;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasAge {
    fn age(&self) -> &u64;
}

#[derive(HasField)]
pub struct Pair(pub u32, pub String);

delegate_components! {
    Pair {
        AgeGetterComponent: UseField<Index<0>>,
    }
}

check_components! {
    Pair {
        AgeGetterComponent,
    }
}

fn main() {}
