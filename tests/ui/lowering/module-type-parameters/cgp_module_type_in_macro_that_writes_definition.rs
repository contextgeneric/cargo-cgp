//! Two macros of the program write a whole `#[cgp_fn]` that names the module type `Slot` without
//! its context: one has the name in its own text, and one takes it as an argument. CGP's macros run
//! on the definitions after these macros, so their calls have no part in the mistake. Each
//! `[CGP-E074]` must propose `Slot::<Self>`, and must not blame the macro.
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

macro_rules! leaving {
    ($leave:ident) => {
        #[cgp_fn]
        #[use_type(HasUnitType.Unit)]
        pub fn $leave(&self) {
            let _slot = Slot::Outside;
        }
    };
}

leaving!(leave);

macro_rules! leaving_type {
    ($slot:ident) => {
        #[cgp_fn]
        #[use_type(HasUnitType.Unit)]
        pub fn leave_type(&self) {
            let _slot = $slot::Outside;
        }
    };
}

leaving_type!(Slot);

fn main() {}
