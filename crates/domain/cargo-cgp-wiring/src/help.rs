//! Helping with the causes in a context's wiring. An entry that a provider's table lacks has no
//! `help`, since its headline names the key and the table already.

use cargo_cgp_cause::{CauseHelper, CauseHelperComponent, Help};
use cargo_cgp_wiring_key::is_typeable_key;
use cgp::prelude::*;

use crate::groups::{bind_helps, wire_help};
use crate::{MissingRedirectWiring, MissingWiring, RoutingHint, TypeStatement};

/// Helps with a component that the context does not wire.
///
/// A component whose entries no lookup reaches gets the statement that leads to them, without the
/// advice to wire its key. The statement redirects that key, so an entry for it would conflict.
#[cgp_impl(new HelpMissingWiring)]
impl CauseHelper<MissingWiring> {
    fn cause_helps(&self, cause: &MissingWiring) -> Vec<Help> {
        let MissingWiring {
            component,
            owner,
            fix,
            ..
        } = cause;
        let mut helps = Vec::new();
        helps.extend(similar_key_fix(owner, fix.similar.as_deref()));
        match &fix.routing {
            Some(hint) => helps.push(Help::Whole(routing_help(owner, component, hint))),
            None => helps.extend(entry_helps(owner, component, fix.statement.as_ref())),
        }
        helps
    }
}

/// Helps with a redirect path that no entry terminates.
#[cgp_impl(new HelpMissingRedirectWiring)]
impl CauseHelper<MissingRedirectWiring> {
    fn cause_helps(&self, cause: &MissingRedirectWiring) -> Vec<Help> {
        let MissingRedirectWiring {
            path, context, fix, ..
        } = cause;
        let mut helps = Vec::new();
        helps.extend(similar_key_fix(context, fix.similar.as_deref()));
        if let Some(variant) = &fix.nil_payload.variant {
            helps.push(Help::Whole(format!(
                "the variant `{variant}` has no fields, so it dispatches its payload as `Nil`, \
                 which `use cgp::core::field::types::Nil;` imports"
            )));
        }
        helps.extend(entry_helps(context, path, fix.statement.as_ref()));
        helps
    }
}

/// The `help`s for what the wiring of `context` lacks for `key`: the statement `statement` for an
/// abstract type, and an entry for any other key. There are none for a key that cannot be written
/// as it prints.
fn entry_helps(context: &str, key: &str, statement: Option<&TypeStatement>) -> Vec<Help> {
    let helps = match statement {
        Some(statement) if is_typeable_key(&statement.key) => bind_helps(context, statement),
        None if is_typeable_key(key) => vec![wire_help(context, key)],
        _ => Vec::new(),
    };
    helps.into_iter().map(Help::Grouped).collect()
}

/// The `help` for a component that `context` does not wire, when no lookup reaches the entries it
/// wires for the component: the namespace join or the `open` statement that would route the
/// lookup to them.
/// The macro accepts either one only before the entries.
fn routing_help(context: &str, component: &str, hint: &RoutingHint) -> String {
    let statement = match hint {
        RoutingHint::JoinNamespace => "namespace DefaultNamespace;".to_owned(),
        RoutingHint::Open => format!("open {component};"),
    };
    format!("add `{statement}` to the wiring of `{context}`, before its entries")
}

/// The near-miss `help` for a key missing from `context`'s wiring, when it wires a similar one.
fn similar_key_fix(context: &str, similar: Option<&str>) -> Option<Help> {
    let similar = similar?;
    Some(Help::Whole(format!(
        "a similar key exists in the wiring of `{context}`: `{similar}`"
    )))
}
