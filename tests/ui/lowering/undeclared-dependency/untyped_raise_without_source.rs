//! An untyped `.raise_error()` in `#[handle_error]` bodies whose source type nothing lists.
//!
//! rustc reports `E0277`, the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not
//! satisfied, with its caret on the magic method's name in each host, and the tool passes it
//! through unchanged, naming the generated `__Context__` and leaving the source type as `_`.
//! Without a turbofish, `.raise_error()` does not add a bound. Both methods have a receiver, so
//! their `CanRaiseErrorWithContext` for the inferred `ParseIntError` must come from the attribute's
//! list or another dependency, and neither the `#[cgp_fn]` function nor the `#[cgp_impl]` provider
//! declares it. The fix is `#[handle_error(ParseIntError)]` or
//! `.raise_error::<ParseIntError>()`.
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
