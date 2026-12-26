//! A function of a `#[cgp_module]` names a variant of the module's own `Slot` inside `matches!`.
//! The module's macro writes the context into its own types in a body without an import, and it
//! does not read the tokens of a macro's call either. `[CGP-E074]` must say so in a note, and the
//! `help` must write the context, as `Slot::<Self>`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E074

use cgp::prelude::*;

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

#[cgp_module(HasSlotTypes)]
#[use_type(HasUnitType.Unit)]
pub mod slot_types {
    use super::HasUnitType;

    pub enum Slot {
        Inside { unit: Unit },
        Outside,
    }

    pub fn is_inside(slot: &Slot) -> bool {
        matches!(slot, Slot::Inside { .. })
    }
}

fn main() {}
