//! A function of a `#[cgp_module]` names a variant of the module's own `Slot` inside `matches!`.
//! The module's macro rewrites its own types in a body without an import, and it does not read the
//! tokens of a macro's call either. The message must say that the variant lacks its context there,
//! and that the fix is `Slot::<Self>::Inside`. Today, rustc's `E0284` speaks of a parameter
//! `Context`, which the module does not declare.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
