//! Contexts whose wiring looks an abstract type up at a path, and binds nothing there.
//!
//! `App` joins the namespace that holds `HasUnitType`, and `Labels` opens `HasLabelType` and binds
//! its type for `u32` alone. One check of `Labels` is for an array, which a path cannot hold as a
//! segment, since the macro reads its brackets as a list. That error therefore has no help.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E103 CGP-E113

use cgp::prelude::*;

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasUnitType {
    type Unit;
}

#[cgp_type]
pub trait HasLabelType<Kind> {
    type Label;
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
    }
}

check_components! {
    App {
        UnitTypeProviderComponent,
    }
}

pub struct Labels;

delegate_components! {
    Labels {
        open LabelTypeProviderComponent;

        @LabelTypeProviderComponent.u32: UseType<String>,
    }
}

check_components! {
    Labels {
        LabelTypeProviderComponent: u64,
        LabelTypeProviderComponent: [[u8; 2]],
    }
}

fn main() {}
