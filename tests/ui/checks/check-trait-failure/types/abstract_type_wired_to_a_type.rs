//! An abstract type whose key is wired to a type, where a provider belongs.
//!
//! Each context is in a module of its own. Two have an entry for the plain key, one of them with
//! the short name in scope, and a `type` statement can stand in its place. The other two wire the
//! type behind a path and in a table of types, where the plain statement would not replace the
//! entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E115

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasUnitType {
        type Unit: Copy;
    }
}

pub mod by_key {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProviderComponent;

    pub struct ByKey;

    delegate_and_check_components! {
        ByKey {
            ScalarTypeProviderComponent: f64,
        }
    }
}

pub mod by_short_name {
    use cgp::prelude::*;

    use crate::types::scalar_type_provider::Scalar;

    pub struct ByShortName;

    delegate_and_check_components! {
        ByShortName {
            Scalar: f32,
        }
    }
}

pub mod by_path {
    use cgp::prelude::*;

    use crate::types::UnitTypeProviderComponent;

    pub struct ByPath;

    delegate_components! {
        ByPath {
            namespace DefaultNamespace;

            @app.types.UnitTypeProviderComponent: u8,
        }
    }

    check_components! {
        ByPath {
            UnitTypeProviderComponent,
        }
    }
}

pub mod in_table {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProviderComponent;

    pub struct InTable;

    delegate_components! {
        new Types {
            ScalarTypeProviderComponent: u16,
        }
    }

    delegate_components! {
        InTable {
            ScalarTypeProviderComponent: Types,
        }
    }

    check_components! {
        InTable {
            ScalarTypeProviderComponent,
        }
    }
}

fn main() {}
