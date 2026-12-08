//! An untyped `.raise_error()` in `#[handle_error]` bodies whose source type nothing lists.
//!
//! Without a turbofish, `.raise_error()` adds no bound, so its `CanRaiseError` for the inferred
//! `ParseIntError` must come from the attribute's list or another dependency. Neither the
//! `#[cgp_fn]` function nor the `#[cgp_impl]` provider lists it, and rustc reports `E0277`, the
//! trait bound `__Context__: CanRaiseError<_>` is not satisfied, with its caret on the magic
//! method's name in each host. The tool passes the error through, naming the generated
//! `__Context__` and leaving the source type as `_`; the fix is `#[handle_error(ParseIntError)]`
//! or `.raise_error::<ParseIntError>()`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_level(&self, text: &str) -> Result<u32, Error> {
    text.parse::<u32>().raise_error()
}

#[cgp_component(LevelLoader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoadLevel {
    fn load_level(&self, text: &str) -> Result<u32, Error>;
}

#[cgp_impl(new LoadLevel)]
#[handle_error]
impl LevelLoader {
    fn load_level(&self, text: &str) -> Result<u32, Error> {
        text.parse::<u32>().raise_error()
    }
}

fn main() {}
