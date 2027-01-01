//! `type` statements whose name resolves to nothing: a short name that is not imported, and one
//! that is misspelled.
//!
//! Each context is in a module of its own. Three lack an import: of a type of this crate, of
//! `Error` from `cgp`, and of a name in a path. Three misspell a name: one that is in scope, one
//! that is not, and one beside the right statement, where an edit would bind the type twice. The
//! last one names a short name that two abstract types have, so rustc's error stays, which lists
//! both.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041 CGP-E042
//@json

pub mod shop {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[cgp_type]
    #[prefix(@shop.types in DefaultNamespace)]
    pub trait HasUnitType {
        type Unit;
    }

    #[cgp_type]
    pub trait HasLabelType {
        type Label;
    }
}

pub mod mall {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasLabelType {
        type Label;
    }
}

/// A struct with the name of the abstract type, which a statement cannot bind.
pub mod units {
    pub struct Scalar;
}

pub mod not_imported {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type Scalar = f64;
        }
    }
}

pub mod error_not_imported {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type Error = String;
        }
    }
}

pub mod not_imported_in_path {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            type @shop.types.Unit = u8;
        }
    }
}

pub mod misspelled {
    use cgp::prelude::*;

    #[allow(unused_imports)]
    use crate::shop::scalar_type_provider::Scalar;

    pub struct App;

    delegate_components! {
        App {
            type Scaler = f64;
        }
    }
}

pub mod misspelled_and_not_imported {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type Scaler = f64;
        }
    }
}

pub mod misspelled_beside_right_one {
    use cgp::prelude::*;

    use crate::shop::scalar_type_provider::Scalar;

    pub struct App;

    delegate_components! {
        App {
            type Scalar = f32;
            type Scaler = f64;
        }
    }
}

pub mod two_of_one_name {
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type Label = String;
        }
    }
}

fn main() {}
