//! Helping with the causes in a context's wiring or a provider's table.

use cargo_cgp_wiring_key::is_typeable_key;
use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{
    KeySegment, MissingDispatchEntry, MissingRedirectWiring, MissingWiring, RoutingHint,
};
use crate::diagnosis::wording::{
    Grouped, Help, add_entry_help, missing_entry_lead, missing_wiring_lead, wire_help,
};

/// Helps with a component that the context does not wire.
#[cgp_impl(new HelpMissingWiring)]
impl CauseHelper<MissingWiring> {
    fn cause_helps(&self, cause: &MissingWiring) -> Vec<Help> {
        let MissingWiring {
            component,
            owner,
            fix,
        } = cause;
        let mut helps = Vec::new();
        helps.extend(similar_key_fix(owner, fix.similar.as_deref()));
        let routing = fix.routing.as_ref();
        helps.extend(routing.map(|hint| Help::Whole(routing_help(owner, component, hint))));
        helps.push(Help::Grouped(wire_help(owner, component)));
        helps
    }

    fn shared_lead(&self, cause: &MissingWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.owner, &cause.component))
    }
}

/// Helps with a redirect path that no entry terminates.
#[cgp_impl(new HelpMissingRedirectWiring)]
impl CauseHelper<MissingRedirectWiring> {
    fn cause_helps(&self, cause: &MissingRedirectWiring) -> Vec<Help> {
        let MissingRedirectWiring { path, context, fix } = cause;
        let mut helps = Vec::new();
        match (&fix.similar, &fix.segment) {
            (Some(near), Some(segment)) => {
                helps.push(Help::Whole(key_segment_help(near, segment)));
            }
            _ => helps.extend(similar_key_fix(context, fix.similar.as_deref())),
        }
        if let Some(variant) = &fix.nil_payload.variant {
            helps.push(Help::Whole(format!(
                "the variant `{variant}` has no fields, so it dispatches its payload as `Nil`, \
                 which `use cgp::core::field::types::Nil;` imports"
            )));
        }
        if is_typeable_key(path) {
            helps.push(Help::Grouped(wire_help(context, path)));
        }
        helps
    }

    fn shared_lead(&self, cause: &MissingRedirectWiring) -> Option<Grouped> {
        Some(missing_wiring_lead(&cause.context, &cause.path))
    }
}

/// Helps with an entry that a provider's table lacks.
#[cgp_impl(new HelpMissingDispatchEntry)]
impl CauseHelper<MissingDispatchEntry> {
    fn cause_helps(&self, cause: &MissingDispatchEntry) -> Vec<Help> {
        let MissingDispatchEntry { key, table } = cause;
        if is_typeable_key(key) {
            vec![Help::Grouped(add_entry_help(table, key))]
        } else {
            Vec::new()
        }
    }

    fn shared_lead(&self, cause: &MissingDispatchEntry) -> Option<Grouped> {
        Some(missing_entry_lead(&cause.table, &cause.key))
    }
}

/// The `help` for a component that `context` does not wire, when no lookup reaches the entries it
/// wires for the component: the namespace join, the inheritance, or the `open` statement that would
/// route the lookup to them.
fn routing_help(context: &str, component: &str, hint: &RoutingHint) -> String {
    match hint {
        RoutingHint::JoinNamespace => {
            format!("add `namespace DefaultNamespace;` to the wiring of `{context}`")
        }
        RoutingHint::InheritNamespace { namespace } => format!(
            "make `{namespace}` inherit `DefaultNamespace`, as \
             `cgp_namespace! {{ new {namespace}: DefaultNamespace {{ … }} }}`"
        ),
        RoutingHint::Open => {
            format!("add `open {component};` to the wiring of `{context}`, before its entries")
        }
    }
}

/// The `help` for a near miss `near` that lacks a segment for one of its component's parameters:
/// the parameter, and the generic key to write in its place.
///
/// Precondition: `near`'s first segment names the component, as it does for every near miss that
/// [`key_segment_fix`](crate::diagnosis::key_segment_fix) gives a key, since the near miss keeps
/// the missing path's first segment.
fn key_segment_help(near: &str, segment: &KeySegment) -> String {
    let component = near
        .trim_start_matches('@')
        .split('.')
        .next()
        .unwrap_or_default();
    format!(
        "the key `{near}` lacks a segment for the parameter `{}` of `{component}`; write it as `{}`",
        segment.param, segment.key
    )
}

/// The near-miss `help` for a key missing from `context`'s wiring, when it wires a similar one.
fn similar_key_fix(context: &str, similar: Option<&str>) -> Option<Help> {
    let similar = similar?;
    Some(Help::Whole(format!(
        "a similar key exists in the wiring of `{context}`: `{similar}`"
    )))
}
