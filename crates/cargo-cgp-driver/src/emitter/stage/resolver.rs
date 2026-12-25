//! The step after the stages: the typed root-cause resolver, and the text rewrite when it declines.
//!
//! A diagnostic that no stage claimed is offered to the typed resolver. A resolution replaces the
//! diagnostic's header and helps and leaves its `root cause:` note for the flush; when the resolver
//! declines, the wiring-message rename and the overflow rewrite run as the fallback. Either way the
//! emitter's final tail post-processes, de-duplicates, and buffers the result.

use cargo_cgp_claim::Claim;
use cargo_cgp_diagnosis_plan::{CauseSignature, PendingNote, PlanResolved};
use cargo_cgp_item_names::{
    CHECK_COMPONENTS_TRAIT_PREFIX, DELEGATE_AND_CHECK_COMPONENTS_TRAIT_PREFIX,
};
use cargo_cgp_leaf::{Leaf, Resolved};
use cargo_cgp_plan::DiagKind;
use cargo_cgp_providers::NotAProvider;
use cargo_cgp_rewrite::{RewriteMessage, RewriteRequiredFor};
use cargo_cgp_rustc_anchors::{AnchorInput, CanResolveFailure};
use cargo_cgp_rustc_overflow::CanExplainOverflow;
use cargo_cgp_signals::{is_method_bounds_text, overflow_requirement_rest};
use cargo_cgp_trait_misuse::IsMisusedProvider;
use cargo_cgp_wiring_overflow::{
    RewriteWiringOverflow, WiringOverflow, is_recursion_limit_help_text, wiring_overflow_help,
};
use cgp::prelude::*;
use rustc_errors::codes::{E0271, E0275, E0277, E0308, E0599};
use rustc_errors::{DiagInner, DiagMessage, MultiSpan, Style, Sublevel, Suggestions};
use rustc_span::Span;

use crate::emitter::edit::{
    diag_kind, diagnostic_spans, is_no_matching_item, is_question_mark_cascade, main_message_text,
    mentions_wiring, rewrite_messages, strip_method_probe_advice, subdiag,
};

/// What the resolver's step made of a diagnostic that no stage claimed.
pub enum Resolution {
    /// The downstream check re-report of a `#[cgp_impl]` consumer-trait mistake, a pure consequence
    /// of the `[CGP-E032]` already shown.
    Drop,
    /// A resolved failure: the diagnostic now carries the plan's header and helps.
    Resolved(Box<ResolvedFailure>),
    /// The resolver declined.
    Declined {
        /// Whether the text fallback changed the diagnostic.
        rewritten: bool,
    },
}

/// A failure the resolver traced, with what the emitter's final tail needs from it.
pub struct ResolvedFailure {
    /// The traced root causes and their chains.
    pub resolved: Resolved,
    /// The span-independent signature of the cause, for the de-duplication ledger.
    pub cause_signature: String,
    /// What the transform left for the final tail.
    pub transformed: TransformedResolution,
}

/// What [`TransformResolved::transform_resolved`] leaves for the rest of the transform: the note
/// the flush renders, the class headline the de-duplication ledger records, and whether the block
/// may coalesce with others sharing its cause.
pub struct TransformedResolution {
    /// The `root cause:` note, rendered at the flush.
    pub note: PendingNote,
    /// The class headline, and the provider form a declined re-report may carry instead.
    pub headers: Vec<String>,
    /// Whether the block may coalesce at the flush with others sharing its root cause.
    pub coalesces: bool,
}

/// Transform a resolvable wiring failure around its dependency tree, or, when the resolver
/// declines, run the wiring-message rename and the overflow rewrite as the fallback. `cx` is `None`
/// when no compiler handle is in scope, which the text fallback does not need. A failing check's
/// re-report of a `#[cgp_impl]` mistake already shown is dropped.
#[cgp_fn]
#[uses(
    CauseSignature,
    RestatesCgpImplMisuse,
    RewriteDiagnostic,
    RewriteWiringOverflow,
    TransformResolved
)]
pub fn resolve_or_rewrite(
    &self,
    cx: Option<impl CanResolveFailure + CanExplainOverflow>,
    diag: &mut DiagInner,
) -> Resolution {
    if let Some((resolved, span, at_call)) = try_resolve(cx.as_ref(), diag) {
        // The downstream check re-report of a `#[cgp_impl]` consumer-trait mistake (its provider
        // struct failing `NotAProvider` because its impl targets the wrong trait) is dropped. A
        // failing requirement of that impl resolves to a cause of its own and is kept.
        if self.restates_cgp_impl_misuse(&resolved) {
            return Resolution::Drop;
        }
        let cause_signature = self.cause_signature(&resolved);
        let transformed = self.transform_resolved(diag, &resolved, span, at_call);
        return Resolution::Resolved(Box::new(ResolvedFailure {
            resolved,
            cause_signature,
            transformed,
        }));
    }
    // A CGP consumer-method `E0599` the resolver declined still carries rustc's method-probe
    // advice: the associated-function framing and the "use associated function syntax instead"
    // suggestion, both artifacts of the provider's `self`-less methods, the second actively wrong.
    // Strip that noise so the unmet wiring bound the diagnostic also names is not outranked by it.
    if diag.code == Some(E0599)
        && main_message_text(diag).is_some_and(is_method_bounds_text)
        && mentions_wiring(diag)
    {
        strip_method_probe_advice(diag);
    }
    // A wiring overflow is worded by why its lookup never resolves; one the walk does not explain
    // (it follows from an unresolved type, say) keeps rustc's wording.
    let overflow = wiring_overflow(cx.as_ref(), diag);
    let mut rewritten =
        (diag.code != Some(E0275) || overflow.is_some()) && self.rewrite_diagnostic(diag);
    if let Some(overflow) = &overflow
        && let Some(header) =
            main_message_text(diag).and_then(|text| self.rewrite_wiring_overflow(text, overflow))
    {
        diag.messages = vec![(DiagMessage::Str(header.into()), Style::NoStyle)];
        rewritten = true;
        // The note pointing at the generated `__Check…` trait names something the user never
        // wrote, whose location the kept caret already covers, and rustc's advice to raise the
        // recursion limit cannot fix a lookup that never ends.
        diag.children.retain(|child| {
            !child.messages.iter().any(|(message, _)| {
                matches!(
                    message,
                    DiagMessage::Str(text)
                        if text.contains(CHECK_COMPONENTS_TRAIT_PREFIX)
                            || text.contains(DELEGATE_AND_CHECK_COMPONENTS_TRAIT_PREFIX)
                            || is_recursion_limit_help_text(text)
                )
            })
        });
        diag.children
            .push(subdiag(Sublevel::Help, wiring_overflow_help(overflow)));
    }
    Resolution::Declined { rewritten }
}

/// Whether `resolved` is the downstream check re-report of a detected consumer-trait mistake:
/// every cause a `NotAProvider` leaf naming that mistake's provider struct and the provider trait
/// its header should have targeted. Such a failure is a consequence of the `[CGP-E032]` already
/// shown. A requirement of that impl which fails on its own, such as a field the context lacks,
/// resolves to its own cause through the impl as written, so a report carrying it is kept.
#[cgp_fn]
#[uses(IsMisusedProvider)]
pub fn restates_cgp_impl_misuse(&self, resolved: &Resolved) -> bool {
    !resolved.causes.is_empty()
        && resolved.causes.iter().all(|cause| {
            matches!(
                &cause.leaf,
                Leaf::NotAProvider(NotAProvider { provider, provider_trait, .. })
                    if self.is_misused_provider(provider, provider_trait)
            )
        })
}

/// Resolve `diag`'s failure to its root-cause dependency tree(s), or `None` when the resolver
/// cannot trace it to a CGP component failure, so the caller falls back to the text rewrite.
/// Returns the primary span alongside the resolution so the caret can be re-aimed at the entry.
///
/// A candidate is an `E0271`, an `E0277`, or a method-bounds `E0599`. The data-call anchor also
/// takes an argument's `E0308` and a "no method named" `E0599`, and the dispatch-call anchor the
/// latter. A resolution-class `E0599` is declined before any solving, since it arrives during type
/// lowering and solving there would re-enter the held `DiagCtxt` lock.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/overview.md` for the gate.
pub fn try_resolve(
    cx: Option<&impl CanResolveFailure>,
    diag: &DiagInner,
) -> Option<(Resolved, Span, bool)> {
    // A method-bounds `E0599` (not a resolution-class one) is the `E0599` the anchors handle,
    // beside the data-call shape below; see the re-entrancy note above.
    let e0599_method_bounds =
        diag.code == Some(E0599) && main_message_text(diag).is_some_and(is_method_bounds_text);
    // A call to one of CGP's extensible-data operations can also fail before its bounds are
    // checked: the method probe finds no impl of the operation's trait at all (a builder
    // finalized too early has no `finalize_build`), or settles on the one impl left and rejects
    // the call's tag argument (a variant extracted twice is an `E0308`). Both are reported while
    // the calling body is type-checked, as the method-bounds `E0599` is, so the solver may run. The
    // first is also what a call through a `#[cgp_auto_dispatch]` trait gives when the enum lacks a
    // data derive. The gates of the anchors let these two shapes reach only the anchors that read
    // them.
    let data_call_only = is_no_matching_item(diag) || diag.code == Some(E0308);
    // Only a diagnostic reporting an unmet obligation has a chain to walk: a projection or
    // trait-bound failure, or a method whose bounds fail. A coherence conflict (`E0119`) names
    // CGP traits too, but two impls overlapping is not a bound left unmet, so walking it would
    // invent a missing-impl cause.
    if !matches!(diag.code, Some(E0271) | Some(E0277)) && !e0599_method_bounds && !data_call_only {
        return None;
    }
    // A `?`-operator error is about `Try` on the call's result, not about the call's bounds. The
    // `QuestionMarkCascade` stage drops one that follows a recorded CGP failure, and the flush one
    // that came before its failure. Any other is left as rustc wrote it rather than re-anchored
    // onto the call it overlaps.
    if is_question_mark_cascade(diag) {
        return None;
    }
    let primary_span = diag.span.primary_span()?;
    let input = AnchorInput {
        code: diag.code,
        primary_span,
        primary_spans: diag.span.primary_spans(),
        spans: diagnostic_spans(diag),
        message: main_message_text(diag),
        data_call_only,
    };
    let (resolved, at_call) = cx?.resolve_failure(&input)?;
    Some((resolved, primary_span, at_call))
}

/// Transform a resolved wiring failure in place from the rustc-free
/// [`PlanResolved::plan_resolved`]: replace the main message when the plan carries a coded header
/// (re-aiming the caret at the failing entry), then replace the sub-messages with the plan's fix
/// `help`s, dropping rustc's own suggestions; the `root cause:` note is returned for the flush to
/// render. A resolution whose anchor sets [`at_call`](cargo_cgp_rustc_anchors::AnchorRule::at_call)
/// plans as a use-site failure whatever its rustc code, so its class is the consumer the call or
/// the wiring entry needs, except a genuine field-type mismatch, whose `E0271` class is the more
/// specific `[CGP-E004]`.
#[cgp_fn]
#[uses(PlanResolved)]
pub fn transform_resolved(
    &self,
    diag: &mut DiagInner,
    resolved: &Resolved,
    span: Span,
    at_call: bool,
) -> TransformedResolution {
    let kind = match diag_kind(diag) {
        kind if at_call && kind != DiagKind::TypeMismatch => DiagKind::MethodNotFound,
        kind => kind,
    };
    let plan = self.plan_resolved(kind, main_message_text(diag), resolved);
    let coalesces = plan.coalesces();

    if let Some(header) = plan.header {
        diag.messages = vec![(DiagMessage::Str(header.into()), Style::NoStyle)];
        // Re-aim the caret at the failing entry alone: the original span labels restate the
        // replaced message, so they no longer apply.
        diag.span = MultiSpan::from_span(span);
    }

    // The `help`s are applied now; the `root cause:` note is not, because rendering it needs the
    // emission order the flush establishes (see [`PendingNote`]). The flush puts it ahead of
    // these `help`s, so a fix follows the cause it repairs.
    diag.children = plan
        .helps
        .into_iter()
        .map(|help| subdiag(Sublevel::Help, help))
        .collect();
    // Drop rustc's structured suggestions along with its notes: for a use-site failure
    // that includes the misleading "use associated function syntax instead".
    diag.suggestions = Suggestions::Enabled(vec![]);

    TransformedResolution {
        note: plan.note,
        headers: plan
            .class_header
            .into_iter()
            .chain(plan.declined_header)
            .collect(),
        coalesces,
    }
}

/// Why the `E0275` overflow `diag` never resolves, when walking the wiring of its check entry, or
/// of the consumer-method call at its caret, shows it: a cycle, or a lookup that grows
/// ([`CanExplainOverflow`]). `None` for any other diagnostic, and for an overflow the walk
/// does not explain (one that follows from an unresolved type, say), which keeps rustc's
/// wording.
pub fn wiring_overflow(
    cx: Option<&impl CanExplainOverflow>,
    diag: &DiagInner,
) -> Option<WiringOverflow> {
    if diag.code != Some(E0275) {
        return None;
    }
    let span = diag.span.primary_span()?;
    let requirement = overflow_requirement_rest(main_message_text(diag)?)?
        .split_once('`')?
        .0;
    match cx?.explain_overflow(span, requirement)? {
        Claim::Take(reason) => Some(reason),
        Claim::Drop => None,
    }
}

/// Rewrite every recognized CGP wiring message in `diag`, in place: the first fallback text pass
/// for a diagnostic the typed resolver declined. The primary header takes the full rewrite
/// (including the coded main-message forms); the children take only the obligation-chain rename,
/// since a CGP error code belongs on a main message and never on a sub-message. A message that is
/// not a wiring form is left untouched, and only a message that is one forces the name map. Returns
/// whether any message changed.
#[cgp_fn]
#[uses(RewriteMessage, RewriteRequiredFor)]
pub fn rewrite_diagnostic(&self, diag: &mut DiagInner) -> bool {
    let mut changed = rewrite_messages(&mut diag.messages, |text| self.rewrite_message(text));
    for child in &mut diag.children {
        changed |= rewrite_messages(&mut child.messages, |text| self.rewrite_required_for(text));
    }
    changed
}
