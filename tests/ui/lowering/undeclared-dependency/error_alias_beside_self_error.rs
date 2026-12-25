//! A provider that uses the unimported abstract type as `Error` and as `Self::Error`.
//!
//! The component requires `HasErrorType` of the context. One import,
//! `#[use_type(HasErrorType.Error)]`, fixes both uses. The tool reports `Self::Error` as
//! `[CGP-E035]`, and that report explains the requirement. So the tool never looks for the bare
//! `Error`, which keeps rustc's `E0425` and its wrong suggestion of `std::error::Error`.
//! `error_alias_without_use_type` shows the bare `Error` alone, which the tool does reword.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
