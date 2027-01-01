//! The import of an abstract type's key, which `#[cgp_type]` declares in a module of its own.
//!
//! The macro re-exports `ScalarTypeProviderComponent` beside the trait, so the fix for `App` and
//! for the header of `UseFloat` imports it from `types`, as it does for any other component, and
//! not from the module `scalar_type_provider`. One path leads to the key, so an editor can apply
//! the fix. `Local` is wired in the trait's own module, where the key needs no import.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041
//@json

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    pub struct Local;

    delegate_components! {
        Local {
            ScalarTypeProviderComponent: UseType<f32>,
        }
    }
}

pub mod contexts {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            ScalarTypeProviderComponent: UseType<f64>,
        }
    }
}

pub mod providers {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProvider;

    #[cgp_impl(new UseFloat)]
    impl ScalarTypeProvider {
        type Scalar = f64;
    }
}

fn main() {}
