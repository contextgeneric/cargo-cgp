#![feature(prelude_import)]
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
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod notes {
    pub struct Note {
        pub why: Self::Error,
    }
    pub type Many = Vec<Self::Error>;
    ///The trait for the `notes` module.
    pub trait Notes {
        ///The `Note` type.
        type Note;
        ///The `Many` type.
        type Many;
        ///The `count` operation.
        fn count(notes: &[Self::Note]) -> usize;
    }
    impl<__Context__> Notes for __Context__ {
        ///The `Note` type.
        type Note = Note;
        ///The `Many` type.
        type Many = Many;
        fn count(notes: &[Self::Note]) -> usize {
            notes.len()
        }
    }
}
pub use notes::*;
fn main() {}
