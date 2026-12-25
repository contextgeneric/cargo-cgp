//! Locating the failing call and the consumer traits it could resolve through.

use cargo_cgp_caret::Operand;
use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_dispatch_walks::is_auto_dispatch_trait;
use cargo_cgp_rustc_handle::{HasTcx, byte_range};
use cargo_cgp_rustc_method_traits::traits_with_method;
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_wired_types::is_context_adt;
use cgp::prelude::*;
use rustc_errors::codes::E0599;
use rustc_hir::{Expr, ExprKind, HirId};
use rustc_middle::ty::{TyCtxt, TypeVisitableExt as _};
use rustc_span::def_id::DefId;
use rustc_span::{Span, Symbol};

use crate::resolve::anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
    unmet_obligation,
};
use crate::resolve::call_site::{CallForm, UnboundedReceiver, receiver_context, seed_from_call};
use crate::resolve::walk::{ResolveLeaves, class_for};

/// The call-site anchor: resolves a use-site failure by re-reading the failing *call expression*
/// through a CGP consumer trait or a blanket trait, whose class [`class_for`] gives. A receiver
/// typed by a type parameter fails for the bound that its item lacks, as [`UnboundedReceiver`]
/// says. `None` when no method call sits at the primary spans, the receiver's type is not
/// syntactically recoverable, or is no context without type parameters, the obligation of each
/// trait holds, or no placeholder-free root cause is found. Tried after the check,
/// impl, and wrapper anchors, and before the use-site ones.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/call-site.md`.
#[cgp_impl(new CallSite)]
#[uses(ResolveCallSiteThrough<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        self.resolve_call_site_through(input.primary_spans, |_| true)
    }
}

impl HasAnchorRule for CallSite {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::CallSite,
        gate: unmet_obligation,
        at_call: true,
    };
}

/// The dispatch-call anchor: [`CallSite`] for a call through a `#[cgp_auto_dispatch]` trait alone,
/// for the "no method named" `E0599` rustc gives when the trait's blanket impl fails on the enum's
/// own bounds, such as a missing data derive. On a context, only such a trait is tried, so a
/// method that the probe did not find never reaches another trait of that name. A receiver typed by
/// a type parameter is read as [`CallSite`] reads it, through a consumer trait in scope.
#[cgp_impl(new DispatchCall)]
#[uses(HasTcx<'tcx>, ResolveCallSiteThrough<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        self.resolve_call_site_through(input.primary_spans, |trait_did| {
            is_auto_dispatch_trait(tcx, trait_did)
        })
    }
}

impl HasAnchorRule for DispatchCall {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::DispatchCall,
        gate: |input| input.data_call_only && input.code == Some(E0599),
        at_call: true,
    };
}

/// What [`CallSite`] resolves, through the traits that `admits` accepts. A receiver typed by a type
/// parameter does not ask `admits`.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>, UnboundedReceiver<'tcx>)]
fn resolve_call_site_through<'tcx>(
    &self,
    spans: &[Span],
    admits: impl Fn(DefId) -> bool,
) -> Option<Resolved> {
    let tcx = self.tcx();
    for call in method_calls_at(tcx, spans) {
        let Some(context) = receiver_context(tcx, call.receiver) else {
            // A receiver typed by a type parameter of the enclosing item is no context, but a
            // consumer method called on it fails for a bound the item does not declare.
            if let Some(resolved) = self.unbounded_receiver(&call) {
                return Some(resolved);
            }
            continue;
        };
        // Only a monomorphic context ADT can be re-checked: a type with no wiring of its own is no
        // context, and the missing typeck results would have supplied a generic one's arguments.
        if !is_context_adt(tcx, context) || context.has_param() {
            continue;
        }
        for (trait_did, method_did, _) in traits_with_method(tcx, call.method) {
            if !admits(trait_did) {
                continue;
            }
            let Some(top) = seed_from_call(
                tcx,
                context,
                trait_did,
                method_did,
                call.args,
                CallForm::Method,
            ) else {
                continue;
            };
            if holds(tcx, top) {
                continue;
            }
            if let Some(mut resolved) = self.resolve_leaves(top) {
                // A `#[cgp_fn]` / `#[blanket_trait]` blanket trait is consumed like a consumer
                // trait but is not a CGP *component*, so it heads the diagnostic as `[CGP-E003] the
                // trait …`, or as `[CGP-E051]` when it is a builder step. [`class_for`] decides the
                // class.
                class_for(tcx, top).apply(&mut resolved);
                return Some(resolved);
            }
        }
    }
    None
}

/// One method call found at the diagnostic's primary spans: the method name, the receiver
/// expression, the call's argument expressions, and the call expression's id, for which the
/// compiler records the traits in scope.
pub struct MethodCall<'tcx> {
    /// The method's name as written.
    pub method: Symbol,
    /// The receiver expression.
    pub receiver: &'tcx Expr<'tcx>,
    /// The argument expressions, without the receiver.
    pub args: &'tcx [Expr<'tcx>],
    /// The call expression's id, for which the compiler records the traits in scope.
    pub hir_id: HirId,
}

/// Every method-call expression in a local body that one of the diagnostic's primary spans is
/// about. A use-site failure's primary span sits on the method name, on one whole argument, or on
/// the whole call (rustc's re-report where the result is awaited included), so a call is collected
/// when a span overlaps it without lying strictly inside its receiver or one of its arguments. An
/// error inside an argument (an `Rc` passed to a `Send` bound in `person.greet(count(Rc::new(1)))`)
/// is about that argument's own code, and an error elsewhere in the enclosing body is about no
/// call.
pub fn method_calls_at<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<MethodCall<'tcx>> {
    local_body_exprs(tcx)
        .filter_map(|expr| {
            if let ExprKind::MethodCall(segment, receiver, args, _) = expr.kind
                && spans.iter().any(|&span| {
                    is_about_call(span, expr.span, std::iter::once(receiver).chain(args))
                })
            {
                Some(MethodCall {
                    method: segment.ident.name,
                    receiver,
                    args,
                    hir_id: expr.hir_id,
                })
            } else {
                None
            }
        })
        .collect()
}

/// Whether a diagnostic's primary `span` is about the call spanning `call`: it overlaps the call
/// and does not lie strictly inside one of its `operands` (a method call's receiver and arguments,
/// or a path call's arguments). A span equal to a whole argument (the `PhantomData` tag a failing
/// handler call is reported on) is about the call.
pub fn is_about_call<'a, 'tcx: 'a>(
    span: Span,
    call: Span,
    operands: impl IntoIterator<Item = &'a Expr<'tcx>>,
) -> bool {
    cargo_cgp_caret::is_about_call(
        byte_range(span),
        byte_range(call),
        operands.into_iter().map(|operand| Operand {
            range: byte_range(operand.span),
            is_caret: operand.span == span,
        }),
    )
}
