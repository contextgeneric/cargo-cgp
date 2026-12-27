//! The rustc-free model and wording for an orphan-rule namespace-registration failure
//! (`[CGP-E022]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::ORPHAN_FOREIGN_NAMESPACE;

/// Which construct registered the wiring the orphan rule rejected: the two differ only in the
/// idiomatic fix, since the violation (a foreign namespace trait implemented for a foreign key) is
/// identical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrphanTrigger {
    /// A `#[default_impl(... in Namespace)]` or `#[prefix(... in Namespace)]` registering a
    /// component (or per-type default) into the namespace under a component or path key. An impl
    /// that the program wrote by hand counts as one too.
    Register,
    /// A `cgp_namespace! { ForeignNamespace { … } }` block *without* `new`, re-opening a foreign
    /// namespace to add an entry.
    Reopen,
}

/// A recognized orphan-rule namespace registration: a foreign namespace trait implemented locally
/// for a foreign key. Carries the namespace trait name, the key in the programmer's own surface
/// form (a bare component marker, a per-type key, or an `@`-path, never a
/// [`Blanket`](WiringKey::Blanket)), and the construct that generated the impl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanConflict {
    /// The foreign namespace trait.
    pub namespace: String,
    /// The foreign key, as the program wrote it.
    pub key: WiringKey,
    /// The construct that generated the impl.
    pub trigger: OrphanTrigger,
}

/// `key` as the object of "cannot register the foreign …": a bare component, a per-type key, or an
/// `@`-path.
fn orphan_phrase(key: &WiringKey) -> String {
    match key {
        WiringKey::Component(name) => format!("component `{name}`"),
        WiringKey::Type(name) => format!("type `{name}`"),
        WiringKey::Path(path) => format!("path `{path}`"),
        // The decision gives no orphan conflict for a blanket forwarding, which joins a namespace
        // and registers nothing, so no report reaches this arm.
        WiringKey::Blanket(name) => format!("`{name}`"),
    }
}

/// Plans an orphan-rule namespace registration (`[CGP-E022]`). The header names the foreign
/// namespace and key, where an `E0210` names the machinery parameter and an `E0117` neither.
#[cgp_impl(new PlanOrphanConflict)]
#[default_impl(OrphanConflict in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<OrphanConflict> {
    fn plan_class(&self, conflict: &OrphanConflict) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{ORPHAN_FOREIGN_NAMESPACE}] cannot register the foreign {} into the foreign \
                 namespace `{}`",
                orphan_phrase(&conflict.key),
                conflict.namespace,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &OrphanConflict) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an orphan-rule namespace registration, by its [`OrphanTrigger`]: a registration is
/// fixed by owning one end (a local key, or registering from the namespace's own crate), while a
/// re-open is fixed by inheriting the namespace into a new local one instead of extending it in
/// place.
#[cgp_impl(new HelpOrphanConflict)]
#[default_impl(OrphanConflict in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<OrphanConflict> {
    fn class_helps(&self, conflict: &OrphanConflict) -> Vec<String> {
        let help = match conflict.trigger {
            OrphanTrigger::Register => format!(
                "own one end of the wiring: key it on a component defined in this crate, or \
                 register it from the crate that defines `{}`",
                conflict.namespace,
            ),
            OrphanTrigger::Reopen => format!(
                "to extend a foreign namespace, define a new local namespace that inherits it: \
                 `cgp_namespace! {{ new MyNamespace: {} {{ … }} }}`",
                conflict.namespace,
            ),
        };
        vec![help]
    }
}
