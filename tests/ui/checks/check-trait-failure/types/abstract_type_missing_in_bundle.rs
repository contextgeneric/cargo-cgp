//! Tables of types that contexts delegate to, and that lack the types they look up in them.
//!
//! One type is missing from the table of `App`, and two from that of `Measured`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E114

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

#[cgp_type]
pub trait HasLabelType {
    type Label;
}

delegate_components! {
    new Types {
        LabelTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    new OtherTypes {
        LabelTypeProviderComponent: UseType<String>,
    }
}

pub struct App;

delegate_components! {
    App {
        ScalarTypeProviderComponent: Types,
    }
}

check_components! {
    App {
        ScalarTypeProviderComponent,
    }
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar, HasUnitType.Unit)]
pub fn measure(&self, scalar: Scalar, unit: Unit) -> (Scalar, Unit) {
    (scalar, unit)
}

pub struct Measured;

delegate_components! {
    Measured {
        [
            ScalarTypeProviderComponent,
            UnitTypeProviderComponent,
        ]: OtherTypes,
    }
}

fn main() {
    Measured.measure(1.0, 2);
}
