//! Abstract types that are bound to a type without the bound that their trait asks for.
//!
//! Each context is in a module of its own: one is checked and one is called, one error type lacks
//! `Debug`, one bound takes an argument, one statement has `UseType<..>` on its right side, and one
//! context lacks a field too.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E006 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E134

pub mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    #[cgp_type]
    #[use_type(HasScalarType.Scalar)]
    pub trait HasQuantityType {
        type Quantity: From<Scalar>;
    }

    #[cgp_type]
    pub trait HasLabelType<Kind> {
        type Label: Copy;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn double(&self, scalar: Scalar) -> (Scalar, Scalar) {
        (scalar, scalar)
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn describe(&self, #[implicit] name: &str, _scalar: Scalar) -> String {
        name.to_owned()
    }
}

/// At a check.
pub mod checked {
    use cgp::prelude::*;

    use crate::types::scalar_type_provider::Scalar;

    pub struct Checked;

    delegate_and_check_components! {
        Checked {
            type Scalar = String;
        }
    }
}

/// At a call.
pub mod called {
    use cgp::prelude::*;

    use crate::types::Double;
    use crate::types::scalar_type_provider::Scalar;

    pub struct Called;

    delegate_components! {
        Called {
            type Scalar = String;
        }
    }

    pub fn run(called: &Called) {
        called.double(String::new());
    }
}

/// `Debug` has a message of its own.
pub mod no_debug {
    use cgp::core::error::error_type_provider::Error;
    use cgp::prelude::*;

    pub struct Failure;

    pub struct NoDebug;

    delegate_and_check_components! {
        NoDebug {
            type Error = Failure;
        }
    }
}

/// The bound takes an argument.
pub mod converted {
    use cgp::prelude::*;

    use crate::types::quantity_type_provider::Quantity;
    use crate::types::scalar_type_provider::Scalar;

    pub struct Converted;

    delegate_and_check_components! {
        Converted {
            type Scalar = f64;
            type Quantity = u8;
        }
    }
}

/// The trait takes an argument.
pub mod labeled {
    use cgp::prelude::*;

    use crate::types::label_type_provider::Label;

    pub struct Labeled;

    delegate_and_check_components! {
        Labeled {
            #[check_params(u32)]
            type Label = String;
        }
    }
}

/// An entry that became a statement keeps its `UseType`.
pub mod wrapped {
    use cgp::core::error::error_type_provider::Error;
    use cgp::prelude::*;

    pub struct Wrapped;

    delegate_and_check_components! {
        Wrapped {
            type Error = UseType<String>;
        }
    }
}

/// A second mistake on the same context.
pub mod without_field {
    use cgp::prelude::*;

    use crate::types::Describe;
    use crate::types::scalar_type_provider::Scalar;

    #[derive(HasField)]
    pub struct WithoutField {
        pub title: String,
    }

    delegate_components! {
        WithoutField {
            type Scalar = String;
        }
    }

    pub fn run(without_field: &WithoutField) {
        without_field.describe(String::new());
    }
}

fn main() {}
