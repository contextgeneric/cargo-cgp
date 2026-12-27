//! Anchoring a failing bound of a generic function, or of a tuple struct, at the call that
//! instantiates it.

use cargo_cgp_leaf::Resolved;
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, HasAnchorRule,
};
use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_components::is_consumer_trait;
use cargo_cgp_rustc_exprs::{ExprTyper, WrittenArg, unify_call_inputs, written_args};
use cargo_cgp_rustc_handle::{HasTcx, byte_range};
use cargo_cgp_rustc_method_calls::is_about_call;
use cargo_cgp_rustc_solver::{holds, unknowns_to_placeholders};
use cargo_cgp_rustc_walk::{ResolveLeaves, class_for};
use cargo_cgp_rustc_wired_types::is_context_adt;
use cgp::prelude::*;
use rustc_errors::codes::{E0271, E0277};
use rustc_hir::def::{CtorKind, CtorOf, DefKind, Res};
use rustc_hir::{Expr, ExprKind, QPath};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt as _, TypingMode};
use rustc_span::def_id::DefId;
use rustc_span::{DUMMY_SP, Span};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// The bound-call anchor: resolves a failing `where` bound of a generic function at a call that
/// names it by path (`fail::<App>()` for `fn fail<Context: CanRaiseError<String>>()`). The
/// function's own bounds, instantiated with the type arguments the call writes in its turbofish and
/// those its arguments write, are the obligations the call asserts, so a CGP consumer trait or a
/// `#[cgp_fn]`/`#[blanket_trait]` blanket trait among them, on a context that the call settles and
/// that holds no type parameter, is seeded and walked as a call through the trait would be when it
/// does not hold. A consumer trait heads the block as `[CGP-E001]`, a blanket trait as
/// `[CGP-E003]`, and a builder step as `[CGP-E051]`. The constructor of a tuple struct is such a
/// function too, with the bounds of its struct (`Holder(app)` for `struct Holder<T: GetName>(T)`).
///
/// A call can fail several bounds, each with an error of its own, and rustc's note on an error
/// points at its bound. Where one of the diagnostic's places is a bound of the declaration, that
/// one alone is tried, so an error on another bound of the call keeps its own cause. An error on
/// the whole call that points at none of its bounds is about the value that the call gives, as for
/// `Holder(app)` in `keep(Holder(app))`, and is left alone.
///
/// `None` when no such call sits at the diagnostic's primary spans, or no bound on a context fails
/// resolvably.
#[cgp_impl(new BoundCall)]
#[uses(HasTcx<'tcx>, ResolveLeaves<'tcx>)]
impl<'tcx> AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        let tcx = self.tcx();
        for call in generic_calls_at(tcx, input.primary_spans) {
            for top in failing_context_bounds(tcx, &call, &input.spans) {
                if let Some(mut resolved) = self.resolve_leaves(top) {
                    class_for(tcx, top).apply(&mut resolved);
                    return Some(resolved);
                }
            }
        }
        None
    }
}

impl HasAnchorRule for BoundCall {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::BoundCall,
        gate: called_function_bound,
        at_call: true,
    };
}

/// A failing bound of what a call names: on its trait (`E0277`), or on an associated type
/// it constrains (`E0271`).
fn called_function_bound(input: &AnchorInput<'_>) -> bool {
    matches!(input.code, Some(E0277) | Some(E0271))
}

/// One call to a generic function, or to the constructor of a generic tuple struct, found at the
/// diagnostic's primary spans.
struct GenericCall<'tcx> {
    fn_did: DefId,
    callee: &'tcx rustc_hir::Path<'tcx>,
    args: &'tcx [Expr<'tcx>],
    /// Whether the diagnostic marks the whole call, and not its function or an argument.
    is_marked_whole: bool,
}

/// Every call in a local body to a free generic function, or to the constructor of a generic tuple
/// struct, named by path (`f::<T>(…)`, `f(…)`) that one of the diagnostic's primary spans is about
/// ([`is_about_call`]); a caret on the turbofish is inside the callee, so it is about the call.
fn generic_calls_at<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<GenericCall<'tcx>> {
    local_body_exprs(tcx)
        .filter_map(|expr| {
            if let ExprKind::Call(callee, args) = expr.kind
                && let ExprKind::Path(QPath::Resolved(None, path)) = callee.kind
                && let Res::Def(DefKind::Fn | DefKind::Ctor(CtorOf::Struct, CtorKind::Fn), fn_did) =
                    path.res
                && !path_params(tcx, fn_did).is_empty()
                && let mut carets = spans
                    .iter()
                    .filter(|&&span| is_about_call(span, expr.span, args))
                    .peekable()
                && carets.peek().is_some()
            {
                Some(GenericCall {
                    fn_did,
                    callee: path,
                    args,
                    is_marked_whole: carets
                        .all(|&span| byte_range(span).contains(byte_range(expr.span))),
                })
            } else {
                None
            }
        })
        .collect()
}

/// The generic parameters that the path of a function takes, which are those of the struct for the
/// constructor of a tuple struct: a constructor has none of its own.
fn path_params(tcx: TyCtxt<'_>, fn_did: DefId) -> &[ty::GenericParamDef] {
    let owner = match tcx.def_kind(fn_did) {
        DefKind::Ctor(..) => tcx.parent(fn_did),
        _ => fn_did,
    };
    &tcx.generics_of(owner).own_params
}

/// The bounds of `call`'s function on a CGP consumer or blanket trait whose `Self` is a context,
/// instantiated for the call, that do not hold. The function's parameters start as fresh variables;
/// its turbofish's written types and its arguments' types, as [`ExprTyper`] reads them, are unified
/// in, and whatever stays unknown becomes a rigid placeholder the walk never reports on.
///
/// Only the bounds at one of `places` count, where any bound of the declaration is there. Where
/// none is, a call that is marked whole has no such bound, since the error is about its value.
fn failing_context_bounds<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &GenericCall<'tcx>,
    places: &[Span],
) -> Vec<ty::PolyTraitClause<'tcx>> {
    let param_env = ty::ParamEnv::empty();
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let fn_args = infcx.fresh_args_for_item(DUMMY_SP, call.fn_did);

    // The turbofish fills the explicit type parameters in order; `impl Trait` arguments' synthetic
    // parameters take none, and a const argument is left unknown.
    if let Some(written) = written_args(tcx, call.callee) {
        let explicit = path_params(tcx, call.fn_did)
            .iter()
            .filter(|param| !matches!(param.kind, ty::GenericParamDefKind::Lifetime))
            .filter(|param| !param.kind.is_synthetic());
        for (param, written) in explicit.zip(written) {
            if let WrittenArg::Type(ty) = written {
                let _ = ocx.eq(
                    &ObligationCause::dummy(),
                    param_env,
                    fn_args.type_at(param.index as usize),
                    ty,
                );
            }
        }
    }
    let typer = ExprTyper::new(&infcx);
    unify_call_inputs(&ocx, call.fn_did, fn_args, call.args, 0, |arg| {
        typer.ty(arg)
    });
    let _ = ocx.try_evaluate_obligations();

    let bounds: Vec<_> = tcx
        .clauses_of(call.fn_did)
        .instantiate(tcx, fn_args)
        .into_iter()
        .collect();
    let is_named = |span: Span| places.contains(&span);
    let any_named = bounds.iter().any(|&(_, span)| is_named(span));
    if !any_named && call.is_marked_whole {
        return Vec::new();
    }
    bounds
        .into_iter()
        .filter(|&(_, span)| !any_named || is_named(span))
        .filter_map(|(clause, _)| {
            let clause = infcx.deeply_resolve_ignoring_regions(clause.skip_norm_wip());
            let clause = tcx.erase_and_anonymize_regions(unknowns_to_placeholders(tcx, clause));
            clause.as_trait_clause()
        })
        .filter(|bound| {
            let self_ty = bound.skip_binder().self_ty();
            let trait_did = bound.skip_binder().def_id();
            is_context_adt(tcx, self_ty)
                && !self_ty.has_param()
                && !self_ty.has_placeholders()
                && (is_consumer_trait(tcx, trait_did) || is_blanket_trait(tcx, trait_did))
        })
        .filter(|bound| !holds(tcx, *bound))
        .collect()
}
