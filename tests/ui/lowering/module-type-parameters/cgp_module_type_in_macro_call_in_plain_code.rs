//! Plain code names a variant of a module's `Slot` inside `matches!`. No `#[use_type]` opens the
//! type here, so the macro's call has no part in the mistake: the same pattern fails outside of it.
//! The message must read as for any plain code, with the fix `Slot::<App>::Inside`, and must not
//! blame `matches!`. Today, rustc's `E0284` speaks of a parameter `Context`, which the program does
//! not declare.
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
}

pub struct App;

delegate_components! {
    App {
        UnitTypeProviderComponent: UseType<u64>,
    }
}

pub fn is_inside(slot: &Slot<App>) -> bool {
    matches!(slot, Slot::Inside { .. })
}

fn main() {}
