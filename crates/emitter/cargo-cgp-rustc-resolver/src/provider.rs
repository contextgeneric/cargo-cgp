//! The provider that resolves a diagnostic through the typed resolver.

use cargo_cgp_emitter::{DiagnosticResolver, DiagnosticResolverComponent, Resolution};
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rejected_derives::RejectedEnums;
use cargo_cgp_rustc_anchors::CanResolveFailure;
use cargo_cgp_rustc_method_calls::CanFindLeftOutContext;
use cargo_cgp_rustc_overflow::CanExplainOverflow;
use cargo_cgp_stage::{HasDiagnosticType, HasFactCx};
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::ResolveOrRewrite;
use crate::rejected_derive::restates_rejected_derive;

/// Asks the resolver's anchors ([`ResolveOrRewrite::resolve_or_rewrite`]), and drops a failure that
/// restates a misused `#[cgp_impl]` header or a rejected derive. The anchors ask the compiler
/// through the context that [`HasFactCx`] builds, as the stages do.
#[cgp_impl(new ResolveThroughAnchors)]
#[uses(ResolveOrRewrite)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl<'tcx> DiagnosticResolver<TyCtxt<'tcx>>
where
    Self: for<'a> HasFactCx<
            'a,
            TyCtxt<'tcx>,
            FactCx: CanResolveFailure
                        + CanExplainOverflow
                        + CanFindLeftOutContext
                        + RejectedEnums
                        + HasSpanType<Span = Span>,
        >,
{
    fn resolve_diagnostic(
        &self,
        #[implicit] rejected_variant_spans: &Vec<Span>,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &mut DiagInner,
    ) -> Resolution {
        let cx = || tcx.map(|tcx| self.fact_cx(tcx));
        match self.resolve_or_rewrite(cx(), diag) {
            Resolution::Resolved(failure)
                if restates_rejected_derive(cx(), rejected_variant_spans, &failure.resolved) =>
            {
                Resolution::Drop
            }
            resolution => resolution,
        }
    }
}
