//! A type of the program in a `type` statement, where the key of an abstract type belongs.
//!
//! The structs `Color`, `Unit`, and `Scalar` are called like abstract types of the program. One
//! key is called `Color`, and two are called `Unit`. The key of `HasScalarType` is in the module
//! `provide_scalar`, after the name that the attribute gives the provider trait, and the tool does
//! not search for such a module.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E063

use cgp::prelude::*;

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasColorType {
        type Color;
    }

    #[cgp_type(ProvideScalar)]
    pub trait HasScalarType {
        type Scalar;
    }

    pub mod lengths {
        use cgp::prelude::*;

        #[cgp_type]
        pub trait HasUnitType {
            type Unit;
        }
    }

    pub mod prices {
        use cgp::prelude::*;

        #[cgp_type]
        pub trait HasUnitType {
            type Unit;
        }
    }
}

pub struct Color;

pub struct Scalar;

pub struct Unit;

pub struct App;

delegate_components! {
    App {
        type Color = u8;
        type Scalar = f64;
        type Unit = u16;
    }
}

fn main() {}
