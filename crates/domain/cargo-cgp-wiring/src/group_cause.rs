//! Stating the causes in a context's wiring or a provider's table together.

use cargo_cgp_cause::{CauseGrouper, CauseGrouperComponent, Grouped};
use cgp::prelude::*;

use crate::groups::{
    missing_entry_lead, missing_wiring_lead, unbound_entry_lead, unbound_type_lead,
};
use crate::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring};

/// States a component that a context does not wire with the others that it does not wire. Where all
/// of them are abstract types, each is stated by the name of its type. Beside any other component,
/// an abstract type is stated by its key.
#[cgp_impl(new GroupMissingWiring)]
impl CauseGrouper<MissingWiring> {
    fn shared_leads(&self, cause: &MissingWiring) -> Vec<Grouped> {
        let unbound = cause.abstract_type.as_ref();
        unbound
            .map(|unbound| unbound_type_lead(&cause.owner, &unbound.name))
            .into_iter()
            .chain([missing_wiring_lead(&cause.owner, &cause.component)])
            .collect()
    }
}

/// States a redirect path that no entry terminates with the other gaps of its context, an abstract
/// type as [`GroupMissingWiring`] does.
#[cgp_impl(new GroupMissingRedirectWiring)]
impl CauseGrouper<MissingRedirectWiring> {
    fn shared_leads(&self, cause: &MissingRedirectWiring) -> Vec<Grouped> {
        let unbound = cause.abstract_type.as_ref();
        unbound
            .map(|unbound| unbound_type_lead(&cause.context, &unbound.name))
            .into_iter()
            .chain([missing_wiring_lead(&cause.context, &cause.path)])
            .collect()
    }
}

/// States an entry that a provider's table lacks with the others that it lacks, an abstract type as
/// [`GroupMissingWiring`] does.
#[cgp_impl(new GroupMissingDispatchEntry)]
impl CauseGrouper<MissingDispatchEntry> {
    fn shared_leads(&self, cause: &MissingDispatchEntry) -> Vec<Grouped> {
        let unbound = cause.abstract_type.as_ref();
        unbound
            .map(|unbound| unbound_entry_lead(&cause.table, &unbound.name))
            .into_iter()
            .chain([missing_entry_lead(&cause.table, &cause.key)])
            .collect()
    }
}
