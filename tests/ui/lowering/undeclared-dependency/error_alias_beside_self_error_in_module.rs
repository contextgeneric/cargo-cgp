//! A `#[cgp_module]` that writes one unimported abstract type as `Error` and as `Self::Error`.
//!
//! One `#[use_type(HasErrorType.Error)]` on the module fixes every use in it. The tool reports
//! `Self::Error` as `[CGP-E035]`, which stands for the bare `Error` in the other functions too,
//! public or private. In a struct of the module, the bare `Error` keeps rustc's `E0425`, since the
//! tool looks for it in the traits and the impls that the macro writes.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_module]
pub mod loads {
    pub struct Failed {
        pub why: Error,
    }

    pub fn load(&self) -> Result<u8, Self::Error> {
        Ok(0)
    }

    pub fn load_more(&self) -> Result<u8, Error> {
        Ok(0)
    }

    fn load_hidden(&self) -> Result<u8, Error> {
        Ok(0)
    }
}

fn main() {}
