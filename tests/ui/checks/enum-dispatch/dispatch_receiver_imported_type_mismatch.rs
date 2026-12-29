//! An enum context wired to `UseDispatch` whose payload uses another error type than the enum.
//!
//! Under receiver dispatch, the method's imported `Error` belongs to the enum, so `UseDispatch`
//! requires each payload's `HasErrorType` to give the enum's own error type. `Mixed` uses `String`
//! and `Loud` uses `u8`. The tool's tree descends through the walk's step for `Loud` to
//! ``[CGP-E116] abstract type `Error` of `HasErrorType` on `Loud` is `u8`, but `String` is
//! required``, with a help to wire `Loud`'s error type. It gets no help about the first variant,
//! since the enum, not the first variant, gives the `Error` each payload must give.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_component(Validator)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanValidate {
    fn validate(#[dispatch] &self) -> Result<(), Error>;
}

pub struct Quiet;

pub struct Loud(pub u8);

impl CanValidate for Quiet {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

impl CanValidate for Loud {
    fn validate(&self) -> Result<(), u8> {
        Err(self.0)
    }
}

delegate_components! {
    Quiet {
        ErrorTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    Loud {
        ErrorTypeProviderComponent: UseType<u8>,
    }
}

#[derive(CgpData)]
pub enum Mixed {
    Quiet(Quiet),
    Loud(Loud),
}

delegate_components! {
    Mixed {
        ErrorTypeProviderComponent: UseType<String>,
        ValidatorComponent: UseDispatch,
    }
}

check_components! {
    Mixed {
        ValidatorComponent,
    }
}

fn main() {}
