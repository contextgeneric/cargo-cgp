//! An error backend's aggregate provider wired by path on a context that does not join
//! `DefaultNamespace`.
//!
//! `App` wires `@cgp.core.error: UseBoxedStdError`, the form the skill teaches. A component reaches
//! its registered path only through the namespace, so the entry never serves a lookup. The call to
//! the `#[handle_error]` method `check_code` then fails. The tool reports missing wiring for
//! `ErrorTypeProviderComponent` and `ErrorRaiserWithContextComponent`, while `App`'s table holds an
//! entry whose path covers both. Neither the headline nor the help names
//! `namespace DefaultNamespace;`. One entry of the tree gives the provider of
//! `ErrorRaiserWithContext<FormattedArguments<'_>>` as `_`, which names no provider. The backend
//! comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@aux-build: cgp-test-error-std
//@quality: usability
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E113

use cgp::prelude::*;
use cgp_test_error_std::UseBoxedStdError;

#[cgp_fn]
#[handle_error]
pub fn check_code(&self, code: u32) -> Result<u32, Error> {
    if code == 0 {
        Ok(code)
    } else {
        Err(raise_error!("code {code}"))
    }
}

pub struct App;
delegate_components! {
    App {
        @cgp.core.error: UseBoxedStdError,
    }
}
fn main() {
    let _ = App.check_code(1);
}
