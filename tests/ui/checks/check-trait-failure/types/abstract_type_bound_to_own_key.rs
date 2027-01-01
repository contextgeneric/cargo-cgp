//! An abstract type that is bound to its own key.
//!
//! The module imports the short name of the key and declares no `Scalar` of its own, so both sides
//! of the statement name the key.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E006 CGP-E101 CGP-E102 CGP-E134

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }
}

use cgp::prelude::*;

use crate::types::scalar_type_provider::Scalar;

pub struct App;

delegate_and_check_components! {
    App {
        type Scalar = Scalar;
    }
}

fn main() {}
