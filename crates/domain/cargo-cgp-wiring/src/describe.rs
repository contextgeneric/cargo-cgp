//! Wording the causes in a context's wiring or a provider's table.

use cargo_cgp_cause::{CauseDescriber, CauseDescriberComponent};
use cgp::prelude::*;

use crate::code::{DEP_MISSING_DELEGATE_ENTRY, DEP_MISSING_DISPATCH_ENTRY};
use crate::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring, UnboundType};

/// The statement that a context wires nothing for a key: a component marker for a plain missing
/// wiring, or a redirect path for an unterminated namespace lookup.
pub fn missing_wiring(context: &str, key: &str) -> String {
    format!("missing wiring for `{key}` on `{context}`")
}

/// The statement that `place`, the context or the provider that it names, binds no type for
/// `unbound`.
fn unbound_type(unbound: &UnboundType, place: &str) -> String {
    let UnboundType { name, trait_name } = unbound;
    format!("the abstract type `{name}` of `{trait_name}` is not bound {place}")
}

/// Words a component that the context does not wire.
#[cgp_impl(new DescribeMissingWiring)]
impl CauseDescriber<MissingWiring> {
    fn describe_cause(&self, cause: &MissingWiring) -> String {
        match &cause.abstract_type {
            Some(unbound) => unbound_type(unbound, &format!("on `{}`", cause.owner)),
            None => missing_wiring(&cause.owner, &cause.component),
        }
    }

    fn cause_code(&self, _cause: &MissingWiring) -> &'static str {
        DEP_MISSING_DELEGATE_ENTRY
    }
}

/// Words a redirect path that no entry terminates.
#[cgp_impl(new DescribeMissingRedirectWiring)]
impl CauseDescriber<MissingRedirectWiring> {
    fn describe_cause(&self, cause: &MissingRedirectWiring) -> String {
        match &cause.abstract_type {
            Some(unbound) => unbound_type(unbound, &format!("on `{}`", cause.context)),
            None => missing_wiring(&cause.context, &cause.path),
        }
    }

    fn cause_code(&self, _cause: &MissingRedirectWiring) -> &'static str {
        DEP_MISSING_DELEGATE_ENTRY
    }
}

/// Words an entry that a provider's table lacks.
#[cgp_impl(new DescribeMissingDispatchEntry)]
impl CauseDescriber<MissingDispatchEntry> {
    fn describe_cause(&self, cause: &MissingDispatchEntry) -> String {
        match &cause.abstract_type {
            Some(unbound) => unbound_type(unbound, &format!("in provider `{}`", cause.table)),
            None => format!(
                "missing entry for `{}` in provider `{}`",
                cause.key, cause.table
            ),
        }
    }

    fn cause_code(&self, _cause: &MissingDispatchEntry) -> &'static str {
        DEP_MISSING_DISPATCH_ENTRY
    }
}
