//! Wording a cause.

use cgp::prelude::*;

/// Wording a cause in one sentence.
#[cgp_component(CauseDescriber)]
pub trait CanDescribeCause<Cause> {
    /// The one sentence that states `cause`, without its code.
    fn describe_cause(&self, cause: &Cause) -> String;

    /// The `CGP-E1xx` code of `cause`.
    fn cause_code(&self, cause: &Cause) -> &'static str;
}
