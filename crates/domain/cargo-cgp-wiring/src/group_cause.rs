//! Stating the causes in a context's wiring or a provider's table together.

use cargo_cgp_cause::{CauseGrouper, CauseGrouperComponent, Grouped};
use cgp::prelude::*;

use crate::groups::{missing_entry_lead, missing_wiring_lead};
use crate::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring};

/// States a component that a context does not wire with the others that it does not.
#[cgp_impl(new GroupMissingWiring)]
impl CauseGrouper<MissingWiring> {
    fn shared_lead(&self, cause: &MissingWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.owner, &cause.component))
    }
}

/// States a redirect path that no entry terminates with the other gaps of its context.
#[cgp_impl(new GroupMissingRedirectWiring)]
impl CauseGrouper<MissingRedirectWiring> {
    fn shared_lead(&self, cause: &MissingRedirectWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.context, &cause.path))
    }
}

/// States an entry that a provider's table lacks with the others that it lacks.
#[cgp_impl(new GroupMissingDispatchEntry)]
impl CauseGrouper<MissingDispatchEntry> {
    fn shared_lead(&self, cause: &MissingDispatchEntry) -> Option<Grouped> {
        Some(missing_entry_lead(&cause.table, &cause.key))
    }
}
