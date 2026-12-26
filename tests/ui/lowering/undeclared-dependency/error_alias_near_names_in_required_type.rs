//! Providers of a component that requires the abstract type `Error`, beside names that only look
//! like a bare use of it.
//!
//! The import that the component's requirement asks for rewrites a bare `Error` alone. It leaves
//! `Error<u8>` and the `Error` of a function inside the provider, and it does not reach the other
//! of two nested providers. The tool takes each of these for a bare use of the provider around it.
//! So it rewords the wrong place as `[CGP-E035]`, or drops an error that stays, and `LoadAround`
//! gets no report of its own.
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
