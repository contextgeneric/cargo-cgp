//! A source error of another kind than its raiser takes.
//!
//! `RaiseUnimplemented` raises only a source whose `ErrorImplKind` is `IsUnimplemented`. `Failure`
//! implements `core::error::Error`, so its kind is `IsImplemented`. `Failure` has a kind, so the
//! tool names the mismatch of `Kind`, without the help for a source that has none.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::core::base::traits::ErrorImplKind;
use cgp::core::base::types::IsUnimplemented;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;

#[cgp_impl(new RaiseUnimplemented)]
#[use_type(HasErrorType.{Error = String})]
impl<Source: ErrorImplKind<Kind = IsUnimplemented>> ErrorRaiser<Source> {
    fn raise_error(_source: Source) -> String {
        String::new()
    }
}

#[derive(Debug)]
pub struct Failure;

impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("failure")
    }
}

impl core::error::Error for Failure {}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseUnimplemented,
    }
}

check_components! { App { ErrorRaiserComponent: Failure } }

fn main() {}
