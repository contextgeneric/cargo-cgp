//! The rustc-free model and wording for a duplicate-key wiring conflict.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::{
    DUPLICATE_REDIRECT, DUPLICATE_WIRING, MULTIPLE_NAMESPACES, OVERLAPPING_WIRING,
    REDIRECT_COLLISION,
};

/// `key` as the object of "wires … twice" or "redirects … twice".
fn key_noun(key: &WiringKey) -> String {
    match key {
        WiringKey::Component(name) => format!("component `{name}`"),
        WiringKey::Type(name) => format!("type `{name}`"),
        WiringKey::Path(path) => format!("`{path}`"),
        WiringKey::Blanket(trait_name) => format!("every key forwarded through `{trait_name}`"),
    }
}

/// `key` as the object of "wires …, which … already covers": the entry that introduces the
/// overlap.
fn conflicting_phrase(key: &WiringKey) -> String {
    match key {
        WiringKey::Component(name) => format!("component `{name}`"),
        WiringKey::Type(name) => format!("type `{name}`"),
        WiringKey::Path(path) => format!("`{path}`"),
        WiringKey::Blanket(trait_name) => format!("a key through `{trait_name}`"),
    }
}

/// `key` as the subject of "which … already covers": the entry that already claims it.
fn source_phrase(key: &WiringKey) -> String {
    match key {
        WiringKey::Component(name) => format!("component `{name}`"),
        WiringKey::Type(name) => format!("type `{name}`"),
        WiringKey::Path(path) => format!("`{path}`"),
        WiringKey::Blanket(trait_name) => format!("`{trait_name}`"),
    }
}

/// The key that the redirect of `conflict` looks up: its path, with a generic segment for each type
/// parameter of the component, in their order.
fn redirected_key(conflict: &RedirectCollision) -> String {
    let RedirectCollision { path, params, .. } = conflict;
    if params.is_empty() {
        path.clone()
    } else {
        format!("{path}.<{}> {}", params.join(", "), params.join("."))
    }
}

/// A recognized duplicate-key wiring conflict, in the five shapes the decision tells apart. Every
/// shape carries the `context` it is wired on; the wording (and the `[CGP-E0xx]` code) differs by
/// how the two entries relate.
///
/// Each shape's header opens with `conflicting wiring:`, so a reader meets the class before the
/// detail, then states the subject, the key, and how the entries collide, in the programmer's own
/// terms. The compiler's two carets ("first implementation here" / "conflicting implementation")
/// are kept alongside, so the header says *what* collided and the carets say *where*. They are the
/// fix for every shape but a redirect collision, so only that one has a help.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum WiringConflict {
    /// `[CGP-E010]`: two entries wire the same key directly.
    DuplicateWiring(DuplicateWiring),
    /// `[CGP-E011]`: two entries wire distinct keys that overlap.
    OverlappingWiring(OverlappingWiring),
    /// `[CGP-E012]`: a context joins more than one namespace.
    MultipleNamespaces(MultipleNamespaces),
    /// `[CGP-E013]`: one entry redirects the key that the other wires directly.
    RedirectCollision(RedirectCollision),
    /// `[CGP-E014]`: the same key is redirected more than once.
    DuplicateRedirect(DuplicateRedirect),
}

/// Two entries wire the same key directly: the same component or the same `@`-path mapped
/// twice (`CGP-E010`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateWiring {
    /// The context or namespace the entries are wired on.
    pub context: String,
    /// The key both entries wire.
    pub key: WiringKey,
}

/// Two entries wire *overlapping but distinct* keys, so one cannot claim what the other
/// already covers: a generic entry over a specific one, or a path that is a prefix of
/// another (`CGP-E011`). `first` is the key that covers `conflicting`, which may be the key the
/// two entries share when neither covers the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlappingWiring {
    /// The context or namespace the entries are wired on.
    pub context: String,
    /// The key that collides.
    pub conflicting: WiringKey,
    /// The key that covers it, or the key the two entries share.
    pub first: WiringKey,
}

/// A context joins more than one namespace, so two blanket forwardings each cover every key
/// and overlap. `first` and `second` are the two namespace/table trait names (`CGP-E012`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipleNamespaces {
    /// The context that joins the namespaces.
    pub context: String,
    /// The first namespace or table trait.
    pub first: String,
    /// The second namespace or table trait.
    pub second: String,
}

/// One entry redirects the key (via `open` or a namespace) while the other sets it directly to
/// `provider`, so the direct wiring never takes effect; the fix is to wire `provider` under the
/// redirected `path` instead (`CGP-E013`). `provider` is `None` when the direct entry names no
/// provider a reader wrote. `params` are the component's type parameters, which the redirect
/// appends to `path` when it looks the component up, so a generic component is wired one key
/// per parameter value rather than at `path` itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectCollision {
    /// The context or namespace the entries are wired on.
    pub context: String,
    /// The key wired directly.
    pub key: WiringKey,
    /// The path the key is redirected to.
    pub path: String,
    /// The provider the direct entry names, when a reader wrote one.
    pub provider: Option<String>,
    /// The component's type parameters, which the redirect appends to the path.
    pub params: Vec<String>,
}

/// The same key is redirected more than once. `first_path` and `second_path` are the two
/// redirect targets, equal when both redirects point the same way (`CGP-E014`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateRedirect {
    /// The context or namespace the redirects are on.
    pub context: String,
    /// The key redirected twice.
    pub key: WiringKey,
    /// The first redirect's target.
    pub first_path: String,
    /// The second redirect's target.
    pub second_path: String,
}

/// Plans two entries that wire one key (`[CGP-E010]`), whose carets are the fix.
#[cgp_impl(new PlanDuplicateWiring)]
#[default_impl(DuplicateWiring in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<DuplicateWiring> {
    fn plan_class(&self, conflict: &DuplicateWiring) -> ClassPlan {
        let DuplicateWiring { context, key } = conflict;
        ClassPlan {
            header: format!(
                "[{DUPLICATE_WIRING}] conflicting wiring: `{context}` wires {} twice",
                key_noun(key),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &DuplicateWiring) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans two entries whose keys overlap (`[CGP-E011]`), whose carets are the fix.
#[cgp_impl(new PlanOverlappingWiring)]
#[default_impl(OverlappingWiring in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<OverlappingWiring> {
    fn plan_class(&self, conflict: &OverlappingWiring) -> ClassPlan {
        let OverlappingWiring {
            context,
            conflicting,
            first,
        } = conflict;
        ClassPlan {
            header: format!(
                "[{OVERLAPPING_WIRING}] conflicting wiring: `{context}` wires {}, which {} already covers",
                conflicting_phrase(conflicting),
                source_phrase(first),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &OverlappingWiring) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans a context that joins two namespaces (`[CGP-E012]`), whose carets are the fix.
#[cgp_impl(new PlanMultipleNamespaces)]
#[default_impl(MultipleNamespaces in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<MultipleNamespaces> {
    fn plan_class(&self, conflict: &MultipleNamespaces) -> ClassPlan {
        let MultipleNamespaces {
            context,
            first,
            second,
        } = conflict;
        ClassPlan {
            header: format!(
                "[{MULTIPLE_NAMESPACES}] conflicting wiring: `{context}` joins both `{first}` and \
                 `{second}`, but a target type in `delegate_components!` can join only one \
                 namespace",
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &MultipleNamespaces) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans a key that one entry redirects and another wires (`[CGP-E013]`). A redirect looks a
/// component up with its type parameters appended to the path. So for a generic component, the
/// header names the key with a generic segment for each, as
/// `@AreaCalculatorComponent.<Shape> Shape`.
#[cgp_impl(new PlanRedirectCollision)]
#[default_impl(RedirectCollision in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<RedirectCollision> {
    fn plan_class(&self, conflict: &RedirectCollision) -> ClassPlan {
        let RedirectCollision { context, key, .. } = conflict;
        ClassPlan {
            header: format!(
                "[{REDIRECT_COLLISION}] conflicting wiring: `{context}` wires {} directly, but it \
                 is redirected to `{}`",
                key_noun(key),
                redirected_key(conflict),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &RedirectCollision) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Helps with a key that one entry redirects and another wires: the provider of the direct entry,
/// wired under the redirected key. A redirect looks a component up with its type parameters
/// appended to the path. So for a generic component the key takes a generic segment for each, as
/// `@AreaCalculatorComponent.<Shape> Shape`, which serves every parameter value the direct entry
/// served. There is no help when the direct entry names no provider a reader wrote.
#[cgp_impl(new HelpRedirectCollision)]
#[default_impl(RedirectCollision in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<RedirectCollision> {
    fn class_helps(&self, conflict: &RedirectCollision) -> Vec<String> {
        let Some(provider) = conflict.provider.as_ref() else {
            return Vec::new();
        };
        vec![format!(
            "wire the provider `{provider}` with the key `{}`",
            redirected_key(conflict),
        )]
    }
}

/// Plans a key that is redirected twice (`[CGP-E014]`), whose carets are the fix.
#[cgp_impl(new PlanDuplicateRedirect)]
#[default_impl(DuplicateRedirect in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<DuplicateRedirect> {
    fn plan_class(&self, conflict: &DuplicateRedirect) -> ClassPlan {
        let DuplicateRedirect {
            context,
            key,
            first_path,
            second_path,
        } = conflict;
        let header = if first_path == second_path {
            format!(
                "[{DUPLICATE_REDIRECT}] conflicting wiring: `{context}` redirects {} twice, both \
                 times to `{first_path}`",
                key_noun(key),
            )
        } else {
            format!(
                "[{DUPLICATE_REDIRECT}] conflicting wiring: `{context}` redirects {} twice, to \
                 `{first_path}` and to `{second_path}`",
                key_noun(key),
            )
        };
        ClassPlan {
            header,
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &DuplicateRedirect) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}
