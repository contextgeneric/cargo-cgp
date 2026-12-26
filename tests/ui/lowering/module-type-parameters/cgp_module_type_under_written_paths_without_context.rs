//! Plain code names a module type without its context under the name that an import gives it, and
//! by a path with several parts. Each `[CGP-E074]` must name the type `Slot`, and its `help` must
//! write the context after the name that the code uses, as `Place::<App>` and `super::Slot::<App>`.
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

pub mod renamed {
    use super::{App, Slot as Place};

    pub fn is_outside(place: &Place<App>) -> bool {
        if let Place::Outside = place {
            true
        } else {
            false
        }
    }
}

pub mod by_path {
    use super::App;

    pub fn is_outside(slot: &super::Slot<App>) -> bool {
        if let super::Slot::Outside = slot {
            true
        } else {
            false
        }
    }
}

fn main() {}
