//! A provider that uses the unimported abstract type as `Error` and as `Self::Error`.
//!
//! The component requires `HasErrorType` of the context. One import,
//! `#[use_type(HasErrorType.Error)]`, fixes both uses. The tool reports `Self::Error` as
//! `[CGP-E035]` with that import, and drops rustc's `E0425` on the bare `Error`, whose suggestion
//! of `std::error::Error` is wrong. `error_alias_without_use_type` shows the bare `Error` alone.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_impl(new LoadNothing)]
impl Loader {
    fn load(&self) -> Result<String, Error> {
        let _error: Option<Self::Error> = None;
        Ok(String::new())
    }
}

fn main() {}
