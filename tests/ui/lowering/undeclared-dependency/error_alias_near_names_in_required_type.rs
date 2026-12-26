//! Providers of a component that requires the abstract type `Error`, beside names that only look
//! like a bare use of it.
//!
//! The import that the component's requirement asks for rewrites a bare `Error` alone. It leaves
//! `Error<u8>` and the `Error` of a function inside the provider, and it does not reach the other
//! of two nested providers. So the `[CGP-E035]` stands at the bare use, `LoadBesideHelper` and
//! `LoadAround` get a `[CGP-E036]` each, and rustc's error on each other name stays. Beside the two
//! `[CGP-E036]`s, rustc's errors on the qualified type stay too, which the import clears.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035 CGP-E036

use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<u8, Error>;
}

#[cgp_impl(new LoadWithArgument)]
impl Loader {
    fn load(&self) -> Result<u8, Error> {
        let _late: Option<Error<u8>> = None;
        Ok(0)
    }
}

#[cgp_impl(new LoadWithEarlyArgument)]
impl Loader {
    fn load(&self) -> Result<Vec<Error<u8>>, Error> {
        Ok(Vec::new())
    }
}

#[cgp_impl(new LoadBesideHelper)]
impl Loader {
    fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
        fn helper() -> Option<Error> {
            None
        }
        Ok(0)
    }
}

#[cgp_impl(new LoadAround)]
impl Loader {
    fn load(&self) -> Result<u8, <Self as HasErrorType>::Error> {
        #[cgp_impl(new LoadInside)]
        impl Loader {
            fn load(&self) -> Result<u8, Error> {
                Ok(0)
            }
        }
        Ok(0)
    }
}

fn main() {}
