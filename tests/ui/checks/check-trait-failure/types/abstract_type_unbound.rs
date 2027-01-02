//! Contexts that do not bind an abstract type, each in a module of its own.
//!
//! One type is missing at a call and one at a check, two types are missing together, and the error
//! type is missing beside the component that raises errors. One module has another `Scalar` in
//! scope, one has imported the short name already, and one type takes an argument.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E113

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    #[cgp_type]
    pub trait HasUnitType {
        type Unit;
    }

    #[cgp_type { name: ValueTypeAtProviderComponent<Tag>, provider: ValueTypeAtProvider }]
    pub trait HasValueTypeAt<Tag> {
        type Value;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn double(&self, #[implicit] scalar: Scalar) -> (Scalar, Scalar) {
        (scalar, scalar)
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar, HasUnitType.Unit)]
    pub fn measure(&self, scalar: Scalar, unit: Unit) -> (Scalar, Unit) {
        (scalar, unit)
    }

    #[cgp_component(Loader)]
    #[use_type(HasErrorType.Error)]
    pub trait CanLoad {
        fn load(&self) -> Result<u8, Error>;
    }

    #[cgp_impl(new LoadOrFail)]
    #[uses(CanRaiseError<String>)]
    #[use_type(HasErrorType.Error)]
    impl Loader {
        fn load(&self) -> Result<u8, Error> {
            Err(Self::raise_error(String::new()))
        }
    }
}

/// One type, at a call.
pub mod called {
    use cgp::prelude::*;

    use crate::types::Double;

    #[derive(HasField)]
    pub struct Called {
        pub scalar: f64,
    }

    pub fn run(called: &Called) {
        called.double();
    }
}

/// One type, at a check.
pub mod checked {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProviderComponent;

    pub struct Checked;

    delegate_components! {
        Checked {}
    }

    check_components! {
        Checked {
            ScalarTypeProviderComponent,
        }
    }
}

/// Two types at one call.
pub mod two_types {
    use crate::types::Measure;

    pub struct TwoTypes;

    pub fn run(two_types: &TwoTypes) {
        two_types.measure(1.0, 2);
    }
}

/// The error type, beside a component that is no type.
pub mod loading {
    use cgp::prelude::*;

    use crate::types::{LoadOrFail, LoaderComponent};

    pub struct Loading;

    delegate_components! {
        Loading {
            LoaderComponent: LoadOrFail,
        }
    }

    check_components! {
        Loading {
            LoaderComponent,
        }
    }
}

/// The module has another `Scalar`, so an import of the short name would conflict with it.
pub mod name_taken {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProviderComponent;

    pub struct Scalar(pub f64);

    pub struct NameTaken;

    check_components! {
        NameTaken {
            ScalarTypeProviderComponent,
        }
    }
}

/// The module has the short name already, for another context.
pub mod imported {
    use cgp::prelude::*;

    use crate::types::ScalarTypeProviderComponent;
    use crate::types::scalar_type_provider::Scalar as Number;

    pub struct Bound;
    pub struct Imported;

    delegate_components! {
        Bound {
            type Number = f64;
        }
    }

    check_components! {
        Imported {
            ScalarTypeProviderComponent,
        }
    }
}

/// The key of the type takes an argument.
pub mod with_argument {
    use cgp::prelude::*;

    use crate::types::ValueTypeAtProviderComponent;

    pub struct NameTag;
    pub struct WithArgument;

    check_components! {
        WithArgument {
            ValueTypeAtProviderComponent<NameTag>: NameTag,
        }
    }
}

fn main() {}
