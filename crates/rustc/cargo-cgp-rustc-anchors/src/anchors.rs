//! The anchors: what each reads from a diagnostic, what it says apart from a context, and how a
//! list of them is tried.
//!
//! Each anchor recovers the obligation to walk from one failure shape, and the first that succeeds
//! wins, so the order of a list is part of the behaviour. Which anchors are tried, and in which
//! order, is the choice of the context that wires the list.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.

use std::marker::PhantomData;

use cargo_cgp_leaf::Resolved;
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;
use rustc_errors::ErrCode;
use rustc_errors::codes::E0277;
use rustc_span::Span;

/// What the anchors read from a diagnostic.
pub struct AnchorInput<'d> {
    /// The diagnostic's rustc code.
    pub code: Option<ErrCode>,
    /// The first primary span, the caret a check entry matches.
    pub primary_span: Span,
    /// Every primary span. An anchor that re-anchors a diagnostic onto code it sits inside reads
    /// these alone: a secondary label or a note can point at any code the failure passed through.
    pub primary_spans: &'d [Span],
    /// Every span of the diagnostic, labels and notes included.
    pub spans: Vec<Span>,
    /// The diagnostic's main message. The `#[check_providers]` anchor reads it to tell apart the
    /// entries that share one caret, which rustc's message names one component at a time.
    pub message: Option<&'d str>,
    /// Every text of the diagnostic: the main message, and those of its labels, its notes, and its
    /// helps. The use-site anchors read there which type has to implement a trait.
    pub texts: Vec<&'d str>,
    /// Whether the diagnostic's main message states no unmet obligation: a "no method named"
    /// `E0599`, which the data-call and the dispatch-call anchors alone read, or an `E0308` on a
    /// call's argument, which the data-call anchor alone reads.
    pub data_call_only: bool,
}

/// Which anchor a rule is of, so that the order of a list can be stated by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorKind {
    /// A `check_components!` entry.
    CheckEntry,
    /// A `#[check_providers]` entry.
    ProviderCheck,
    /// A hand-written impl on a context.
    ImplSite,
    /// A wrapper impl on a foreign type that holds the context.
    WrapperChain,
    /// The call-site anchor.
    CallSite,
    /// The use-site anchor by wired component.
    UseSite,
    /// The use-site anchor by consumer trait.
    UseSiteConsumer,
    /// A call of a method that the compiler did not find, through a trait of CGP.
    DispatchCall,
    /// A call to an extensible-data operation.
    DataCall,
    /// A provider trait's method called through the provider's path.
    ProviderCall,
    /// A bound of a generic function, or of a tuple struct, that the call instantiates.
    BoundCall,
    /// The use-site anchor by blanket trait.
    UseSiteBlanketTrait,
    /// A `Key -> Table` forwarding entry.
    ForwardingEntry,
}

/// Reading one failure shape: the obligation that a diagnostic of that shape says is unmet, walked
/// to its causes.
#[cgp_component(AnchorResolver)]
pub trait CanResolveAnchor {
    /// The failure behind the diagnostic that `input` was read from. `None` when the diagnostic is
    /// not of the anchor's shape, or when the walk finds no cause that explains it.
    ///
    /// Precondition: the gate of the anchor's [rule](HasAnchorRule) admits `input`. The trait
    /// solver may run, as it may not for a diagnostic of the compiler's type lowering. The
    /// diagnostic names a type, so the compiler has worked out its shortest paths.
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved>;
}

/// What an anchor says that no context changes.
pub struct AnchorRule {
    /// Which anchor this is.
    pub kind: AnchorKind,
    /// Whether the anchor may read this diagnostic.
    pub gate: fn(&AnchorInput<'_>) -> bool,
    /// Whether the resolution plans as a use-site failure whatever its rustc code, apart from an
    /// `E0271`: set by the anchors at a call expression, and by the forwarding-entry anchor, whose
    /// wiring entry fails as the consumer it wires.
    pub at_call: bool,
}

/// The rule of an anchor.
pub trait HasAnchorRule {
    /// The rule.
    const RULE: AnchorRule;
}

/// The rules of a type-level list of anchors.
pub trait HasAnchorRules {
    /// The rule of each anchor, in the order of the list.
    fn rules() -> Vec<AnchorRule>;
}

impl HasAnchorRules for Nil {
    fn rules() -> Vec<AnchorRule> {
        Vec::new()
    }
}

impl<Head: HasAnchorRule, Tail: HasAnchorRules> HasAnchorRules for Cons<Head, Tail> {
    fn rules() -> Vec<AnchorRule> {
        std::iter::once(Head::RULE).chain(Tail::rules()).collect()
    }
}

/// A diagnostic reporting an unmet obligation, as every one does that is not
/// [`data_call_only`](AnchorInput::data_call_only).
pub fn unmet_obligation(input: &AnchorInput<'_>) -> bool {
    !input.data_call_only
}

/// A trait used as a bound, rather than a method call or a projection.
pub fn trait_bound(input: &AnchorInput<'_>) -> bool {
    input.code == Some(E0277)
}

/// Recovering the failure behind a diagnostic, from whichever shape it has.
#[cgp_component(FailureResolver)]
pub trait CanResolveFailure {
    /// The failure behind the diagnostic that `input` was read from, and whether it plans as a
    /// use-site failure, as [`AnchorRule::at_call`] says. `None` when the diagnostic is about no
    /// failure of a CGP construct, or when it does not lead to the obligation that failed.
    ///
    /// Precondition: that of [`resolve_anchor`](CanResolveAnchor::resolve_anchor), apart from the
    /// gate.
    fn resolve_failure(&self, input: &AnchorInput<'_>) -> Option<(Resolved, bool)>;
}

/// Tries each anchor of a type-level list whose gate admits the diagnostic.
///
/// Property: for all lists, `resolve_failure` returns the first resolution in the order of the
/// list, with its anchor's `at_call`. It asks no anchor whose gate is shut, and none after the one
/// that resolves.
pub struct GatedAnchors<Anchors>(pub PhantomData<Anchors>);

#[cgp_impl(GatedAnchors<Nil>)]
impl FailureResolver {
    fn resolve_failure(&self, _input: &AnchorInput<'_>) -> Option<(Resolved, bool)> {
        None
    }
}

#[cgp_impl(GatedAnchors<Cons<Head, Tail>>)]
#[use_provider(Head: AnchorResolver)]
#[use_provider(GatedAnchors<Tail>: FailureResolver)]
impl<Head: HasAnchorRule, Tail> FailureResolver {
    fn resolve_failure(&self, input: &AnchorInput<'_>) -> Option<(Resolved, bool)> {
        let rule = Head::RULE;
        if (rule.gate)(input)
            && let Some(resolved) = Head::resolve_anchor(self, input)
        {
            return Some((resolved, rule.at_call));
        }
        GatedAnchors::<Tail>::resolve_failure(self, input)
    }
}
