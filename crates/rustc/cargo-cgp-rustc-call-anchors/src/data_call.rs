//! Anchoring a failing call to one of CGP's extensible-data operations.

use cargo_cgp_cause::CanRecognizeDataState;
use cargo_cgp_leaf::{Leaf, Resolved};
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_data_traits::is_data_operation;
use cargo_cgp_rustc_exprs::{lower_hir_ty, peel_hir_refs};
use cargo_cgp_rustc_handle::{HasTcx, byte_range};
use cargo_cgp_rustc_method_calls::is_about_call;
use cargo_cgp_rustc_method_traits::trait_items_named;
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_walk::{ResolveLeaves, class_for};
use cgp::prelude::*;
use rustc_errors::ErrCode;
use rustc_errors::codes::E0308;
use rustc_hir::{Expr, ExprKind, HirId, QPath};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::{Span, Symbol};

/// The data-call anchor: a call to one of CGP's extensible-data operations. A mismatched argument
/// (`E0308`) is usually a plain type error, so the anchor then takes only a resolution that
/// explains it ([`accept_data_call`](AcceptDataCall::accept_data_call)).
#[cgp_impl(new DataCall)]
#[uses(ResolveDataCall<'tcx>, AcceptDataCall)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        self.resolve_data_call(input.code, input.primary_spans)
            .filter(|resolved| self.accept_data_call(input, resolved))
    }
}

impl HasAnchorRule for DataCall {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::DataCall,
        gate: |_| true,
        at_call: true,
    };
}

/// Whether `resolved` explains the diagnostic that the data-call anchor read. A mismatched argument
/// is a plain type error unless the walk finds behind it the field or variant that the operation
/// names and the type lacks, or the state of one that it rejects.
#[cgp_fn]
#[uses(CanRecognizeDataState<Leaf>)]
pub fn accept_data_call(&self, input: &AnchorInput<'_>, resolved: &Resolved) -> bool {
    input.code != Some(E0308)
        || resolved
            .causes
            .iter()
            .all(|cause| self.is_data_state(&cause.leaf))
}

/// Resolve a failing call to one of CGP's extensible-data operations (a builder, an extractor, a
/// cast), a method call (`builder.build_field(…)`, `remainder.extract_field(…)`) or a type-relative
/// one (`Shape::from_variant(…)`). The expression typer reads the value the operation is called on
/// through the calls that produced it ([`receiver_context`]), so a builder chain or a remainder
/// bound by a pattern is read without typeck. The call is then seeded and walked like any call-site
/// failure. Only a data trait in scope at the call is a candidate, as in the compiler's own lookup,
/// so a method of another library that shares a name (`builder`, `set`) is never read as a data
/// operation. The result heads the diagnostic as `[CGP-E050]`. `None` when no data call sits at the
/// diagnostic's primary spans, its subject cannot be typed, no root cause is found, or `code` says
/// that the call's result has another type than its place expects ([`is_about`]).
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
fn resolve_data_call<'tcx>(&self, code: Option<ErrCode>, spans: &[Span]) -> Option<Resolved> {
    let tcx = self.tcx();
    for call in data_calls_at(tcx, code, spans) {
        let Some(subject) = call.subject else {
            continue;
        };
        let method_call = call.form == CallForm::DataMethod;
        let in_scope = tcx.in_scope_traits(call.scope).unwrap_or_default();
        let candidates = data_fns_named(tcx, call.name, method_call)
            .into_iter()
            .filter(|&(trait_did, _)| {
                in_scope
                    .iter()
                    .any(|candidate| candidate.def_id == trait_did)
            });
        for (trait_did, fn_did) in candidates {
            let Some(top) = seed_from_call(tcx, subject, trait_did, fn_did, call.args, call.form)
            else {
                continue;
            };
            if holds(tcx, top) {
                continue;
            }
            if let Some(mut resolved) = self.resolve_leaves(top) {
                // A data trait is not a CGP component, and the value it is called on is a
                // context only when it carries wiring ([`class_for`]).
                class_for(tcx, top).apply(&mut resolved);
                return Some(resolved);
            }
        }
    }
    None
}

/// One call found at the diagnostic's primary spans that could be a data operation: the operation's
/// name, the type of the value it is called on (when it can be read), the call's arguments, how it
/// passes them, and the expression the compiler records the traits in scope for (the method call,
/// or a path call's callee).
struct CallOnData<'tcx> {
    name: Symbol,
    subject: Option<Ty<'tcx>>,
    args: &'tcx [Expr<'tcx>],
    form: CallForm,
    scope: HirId,
}

/// Every method call, and every call by a type-relative path (`T::f(…)`), in a local body that one
/// of the primary spans of the diagnostic `code` is about ([`is_about`]), outermost first.
fn data_calls_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    code: Option<ErrCode>,
    spans: &[Span],
) -> Vec<CallOnData<'tcx>> {
    local_body_exprs(tcx)
        .filter_map(|expr| match expr.kind {
            ExprKind::MethodCall(segment, receiver, args, _)
                if is_about(code, spans, expr, std::iter::once(receiver).chain(args)) =>
            {
                Some(CallOnData {
                    name: segment.ident.name,
                    subject: receiver_context(tcx, receiver),
                    args,
                    form: CallForm::DataMethod,
                    scope: expr.hir_id,
                })
            }
            ExprKind::Call(callee, args) => match callee.kind {
                ExprKind::Path(QPath::TypeRelative(qself, segment))
                    if is_about(code, spans, expr, args) =>
                {
                    Some(CallOnData {
                        name: segment.ident.name,
                        subject: lower_hir_ty(tcx, peel_hir_refs(qself)),
                        args,
                        form: CallForm::Path,
                        scope: callee.hir_id,
                    })
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether one of the primary `spans` of the diagnostic `code` is about the operation that `expr`
/// calls on `operands`, by the rule the call-site anchor applies ([`is_about_call`]).
///
/// A mismatched type (`E0308`) on the whole call, or on an expression around it, is about the
/// call's result. rustc reports it beside the operation's own failure, which it does not restate.
fn is_about<'a, 'tcx: 'a>(
    code: Option<ErrCode>,
    spans: &[Span],
    expr: &Expr<'tcx>,
    operands: impl IntoIterator<Item = &'a Expr<'tcx>> + Clone,
) -> bool {
    spans.iter().any(|&span| {
        let on_result = code == Some(E0308) && byte_range(span).contains(byte_range(expr.span));
        !on_result && is_about_call(span, expr.span, operands.clone())
    })
}

/// The traits among CGP's extensible-data operations ([`is_data_operation`]) that declare an
/// associated fn named `name`, each with that fn's `DefId`. A method call (`receiver.name(…)`)
/// looks only at fns taking `self`.
fn data_fns_named(tcx: TyCtxt<'_>, name: Symbol, method_call: bool) -> Vec<(DefId, DefId)> {
    trait_items_named(tcx, name, |item| match item.kind {
        ty::AssocKind::Fn { has_self, .. } => has_self || !method_call,
        _ => false,
    })
    .filter(|&(trait_did, _)| is_data_operation(tcx, trait_did))
    .collect()
}
