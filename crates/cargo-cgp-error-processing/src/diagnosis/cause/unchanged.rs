//! The provider for a cause that an operation has nothing to change on.

use cgp::prelude::*;

use crate::diagnosis::cause::{FixClearer, FixClearerComponent};

/// For a cause without the facts that an operation changes: leaves it as it is.
pub struct LeaveUnchanged;

#[cgp_impl(LeaveUnchanged)]
impl<Cause> FixClearer<Cause> {
    fn clear_fix(&self, _cause: &mut Cause) {}
}
