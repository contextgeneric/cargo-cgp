//! A field that is read by value as an abstract type that has to be `Copy`, on a context that binds
//! the type to `String`.
//!
//! The type is the mistake, and a clone of the field would leave it. `App` is checked, and its
//! provider also reads `name` as a plain `String`, which is a mistake of its own. `Called` reads
//! the one field in a `#[cgp_fn]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E117 CGP-E131

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

#[cgp_component(Reader)]
pub trait CanRead {
    fn read(&self);
}

#[cgp_impl(new ReadBoth)]
#[use_type(HasScalarType.Scalar)]
impl Reader {
    fn read(&self, #[implicit] scalar: Scalar, #[implicit] name: String) {
        let _ = (scalar, name);
    }
}

#[derive(HasField)]
pub struct App {
    pub scalar: String,
    pub name: String,
}

delegate_components! {
    App {
        ReaderComponent: ReadBoth,
        ScalarTypeProviderComponent: UseType<String>,
    }
}

check_components! {
    App {
        ReaderComponent,
    }
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn double(&self, #[implicit] scalar: Scalar) -> (Scalar, Scalar) {
    (scalar, scalar)
}

#[derive(HasField)]
pub struct Called {
    pub scalar: String,
}

delegate_components! {
    Called {
        ScalarTypeProviderComponent: UseType<String>,
    }
}

fn main() {
    let called = Called {
        scalar: String::new(),
    };
    called.double();
}
