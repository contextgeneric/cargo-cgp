//! Plain code names a variant of a module's `Slot` inside `matches!`. No `#[use_type]` opens the
//! type here, so the macro's call has no part in the mistake: the same pattern fails outside of it.
//! `[CGP-E074]` must read as for any plain code, with the context of the signature in its `help`,
//! as `Slot::<App>`, and must not blame `matches!`.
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
