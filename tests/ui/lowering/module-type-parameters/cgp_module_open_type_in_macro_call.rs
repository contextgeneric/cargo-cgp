//! Three bodies open the module type `Slot` and name its variant inside the call of another macro:
//! `matches!` in a `#[cgp_fn]`, `vec!` in a second one, and `matches!` in a `#[cgp_impl]`.
//! `#[use_type]` writes the context into the names of an open type, and it does not read the tokens
//! of a macro's call, so the variant stays without its context. Each `[CGP-E074]` must say so in a
//! note that names the macro, and the `help` must write the context, as `Slot::<Self>`.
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
}

#[cgp_fn]
#[use_type(HasSlotTypes.{open Slot})]
pub fn is_inside(&self, slot: &Slot) -> bool {
    matches!(slot, Slot::Inside { .. })
}

#[cgp_fn]
#[use_type(HasSlotTypes.{open Slot}, HasUnitType.Unit)]
pub fn slots_of(&self, unit: Unit) -> Vec<Slot> {
    vec![Slot::Inside { unit }]
}

#[cgp_component(SlotChecker)]
#[use_type(HasSlotTypes.Slot)]
pub trait CanCheckSlot {
    fn check_slot(&self, slot: &Slot) -> bool;
}

#[cgp_impl(new CheckInside)]
#[use_type(HasSlotTypes.{open Slot})]
impl SlotChecker {
    fn check_slot(&self, slot: &Slot) -> bool {
        matches!(slot, Slot::Inside { .. })
    }
}

fn main() {}
