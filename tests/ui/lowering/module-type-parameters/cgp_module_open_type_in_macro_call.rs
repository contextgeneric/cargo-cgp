//! Three bodies open the module type `Slot` and name its variant inside the call of another macro:
//! `matches!` in a `#[cgp_fn]`, `vec!` in a second one, and `matches!` in a `#[cgp_impl]`.
//! `#[use_type]` rewrites the names of an open type to carry the context, and it does not read the
//! tokens of a macro's call, so the variant stays without its context. The messages must say so,
//! and that the fix is `Slot::<Self>::Inside`. Today, rustc's `E0284` reads like one on a type that
//! was never opened.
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
