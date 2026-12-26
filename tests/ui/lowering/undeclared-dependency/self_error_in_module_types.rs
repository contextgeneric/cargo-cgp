//! `Self::Error` without its import in a struct and in a type alias of a `#[cgp_module]`.
//!
//! The macro lowers these types without the context, so `Self` is the struct in the first, and
//! nothing in the second. rustc's `E0223` suggests paths on the struct's own type, and its `E0433`
//! says that `Self` is not available. The fix is `#[use_type(HasErrorType.Error)]` on the module,
//! with the type written as the bare `Error`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_module]
pub mod notes {
    pub struct Note {
        pub why: Self::Error,
    }

    pub type Many = Vec<Self::Error>;

    pub fn count(notes: &[Note]) -> usize {
        notes.len()
    }
}

fn main() {}
