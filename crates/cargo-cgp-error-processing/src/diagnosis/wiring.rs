//! The rustc-free model and wording for a duplicate-key wiring conflict.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cgp::prelude::*;

use crate::code::{
    DUPLICATE_REDIRECT, DUPLICATE_WIRING, MULTIPLE_NAMESPACES, OVERLAPPING_WIRING,
    REDIRECT_COLLISION,
};
use crate::diagnosis::class_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent};
use crate::diagnosis::span_policy::SpanPolicy;

/// One key of a conflicting `delegate_components!` entry, rendered in the surface form the
/// programmer wrote it. The driver decides which variant a key is by inspecting the impl the
/// conflict lands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WiringKey {
    /// A bare component marker, e.g. `GreeterComponent`.
    Component(String),
    /// An ordinary type used as a wiring key, e.g. the `String` of a per-type default or the
    /// `u64` of a dispatch table: a key that names no component.
    Type(String),
    /// An `@`-path key, in bare surface notation as its entry wrote it (`@a.b`,
    /// `@ComputerComponent.Code.u64`): a generic segment keeps its parameter name, and the
    /// wildcard tail the macros append is left out.
    Path(String),
    /// A blanket forwarding that covers *every* key, tagged by the namespace or table trait
    /// that keys it (e.g. `DefaultNamespace`): the shape a `namespace …;` join or a bare-key
    /// `for` loop lowers to.
    Blanket(String),
}

impl WiringKey {
    /// The key as the object of "wires … twice" or "redirects … twice".
    fn noun(&self) -> String {
        match self {
            WiringKey::Component(name) => format!("component `{name}`"),
            WiringKey::Type(name) => format!("type `{name}`"),
            WiringKey::Path(path) => format!("`{path}`"),
            WiringKey::Blanket(trait_name) => format!("every key forwarded through `{trait_name}`"),
        }
    }

    /// The key as the object of "wires …, which … already covers": the entry that introduces the
    /// overlap.
    fn conflicting_phrase(&self) -> String {
        match self {
            WiringKey::Component(name) => format!("component `{name}`"),
            WiringKey::Type(name) => format!("type `{name}`"),
            WiringKey::Path(path) => format!("`{path}`"),
            WiringKey::Blanket(trait_name) => format!("a key through `{trait_name}`"),
        }
    }

    /// The key as the subject of "which … already covers": the entry that already claims it.
    fn source_phrase(&self) -> String {
        match self {
            WiringKey::Component(name) => format!("component `{name}`"),
            WiringKey::Type(name) => format!("type `{name}`"),
            WiringKey::Path(path) => format!("`{path}`"),
            WiringKey::Blanket(trait_name) => format!("`{trait_name}`"),
        }
    }
}

/// A recognized duplicate-key wiring conflict, in the five shapes the driver tells apart. Every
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

/// The coded header for two entries that wire the same key directly.
pub fn plan_duplicate_wiring(conflict: &DuplicateWiring) -> String {
    let DuplicateWiring { context, key } = conflict;
    format!(
        "[{DUPLICATE_WIRING}] conflicting wiring: `{context}` wires {} twice",
        key.noun(),
    )
}

/// The coded header for two entries whose distinct keys overlap.
pub fn plan_overlapping_wiring(conflict: &OverlappingWiring) -> String {
    let OverlappingWiring {
        context,
        conflicting,
        first,
    } = conflict;
    format!(
        "[{OVERLAPPING_WIRING}] conflicting wiring: `{context}` wires {}, which {} already covers",
        conflicting.conflicting_phrase(),
        first.source_phrase(),
    )
}

/// The coded header for a context that joins more than one namespace.
pub fn plan_multiple_namespaces(conflict: &MultipleNamespaces) -> String {
    let MultipleNamespaces {
        context,
        first,
        second,
    } = conflict;
    format!(
        "[{MULTIPLE_NAMESPACES}] conflicting wiring: `{context}` joins both `{first}` and \
         `{second}`, but a target type in `delegate_components!` can join only one namespace",
    )
}

/// The coded header for a key that one entry redirects and the other wires directly.
pub fn plan_redirect_collision(conflict: &RedirectCollision) -> String {
    let RedirectCollision {
        context, key, path, ..
    } = conflict;
    format!(
        "[{REDIRECT_COLLISION}] conflicting wiring: `{context}` wires {} directly, but it is \
         redirected to `{path}`",
        key.noun(),
    )
}

/// The `help` that names how to fix a redirect collision: wire the direct entry's provider under
/// the redirected key rather than setting the key directly, kept out of the header so the headline
/// stays one short sentence. A redirect looks a component up with its type parameters appended to
/// the path, so for a generic component the key takes them as a generic segment each,
/// `@AreaCalculatorComponent.<Shape> Shape`, which serves every parameter value the direct entry
/// served. The help is omitted when the direct entry names no provider a reader wrote.
pub fn redirect_collision_help(conflict: &RedirectCollision) -> Option<String> {
    let RedirectCollision {
        path,
        provider,
        params,
        ..
    } = conflict;
    let provider = provider.as_ref()?;
    let key = if params.is_empty() {
        path.clone()
    } else {
        format!("{path}.<{}> {}", params.join(", "), params.join("."))
    };
    Some(format!(
        "wire the provider `{provider}` with the key `{key}`"
    ))
}

/// The coded header for a key that is redirected more than once.
pub fn plan_duplicate_redirect(conflict: &DuplicateRedirect) -> String {
    let DuplicateRedirect {
        context,
        key,
        first_path,
        second_path,
    } = conflict;
    if first_path == second_path {
        format!(
            "[{DUPLICATE_REDIRECT}] conflicting wiring: `{context}` redirects {} twice, both times \
             to `{first_path}`",
            key.noun(),
        )
    } else {
        format!(
            "[{DUPLICATE_REDIRECT}] conflicting wiring: `{context}` redirects {} twice, to \
             `{first_path}` and to `{second_path}`",
            key.noun(),
        )
    }
}

/// Plans two entries that wire one key (`[CGP-E010]`), whose carets are the fix.
#[cgp_impl(new PlanDuplicateWiring)]
impl ClassPlanner<DuplicateWiring> {
    fn plan_class(&self, class: &DuplicateWiring) -> ClassPlan {
        ClassPlan {
            header: plan_duplicate_wiring(class),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &DuplicateWiring) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans two entries whose keys overlap (`[CGP-E011]`), whose carets are the fix.
#[cgp_impl(new PlanOverlappingWiring)]
impl ClassPlanner<OverlappingWiring> {
    fn plan_class(&self, class: &OverlappingWiring) -> ClassPlan {
        ClassPlan {
            header: plan_overlapping_wiring(class),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &OverlappingWiring) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans a context that joins two namespaces (`[CGP-E012]`), whose carets are the fix.
#[cgp_impl(new PlanMultipleNamespaces)]
impl ClassPlanner<MultipleNamespaces> {
    fn plan_class(&self, class: &MultipleNamespaces) -> ClassPlan {
        ClassPlan {
            header: plan_multiple_namespaces(class),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &MultipleNamespaces) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans a key that one entry redirects and another wires (`[CGP-E013]`), with a help when a reader
/// wrote the provider.
#[cgp_impl(new PlanRedirectCollision)]
impl ClassPlanner<RedirectCollision> {
    fn plan_class(&self, class: &RedirectCollision) -> ClassPlan {
        ClassPlan {
            header: plan_redirect_collision(class),
            notes: Vec::new(),
            helps: redirect_collision_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &RedirectCollision) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}

/// Plans a key that is redirected twice (`[CGP-E014]`), whose carets are the fix.
#[cgp_impl(new PlanDuplicateRedirect)]
impl ClassPlanner<DuplicateRedirect> {
    fn plan_class(&self, class: &DuplicateRedirect) -> ClassPlan {
        ClassPlan {
            header: plan_duplicate_redirect(class),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &DuplicateRedirect) -> SpanPolicy {
        // rustc's two carets show the colliding entries.
        SpanPolicy::Keep
    }
}
