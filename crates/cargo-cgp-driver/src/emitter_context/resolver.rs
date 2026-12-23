//! The provider that resolves a diagnostic through the typed resolver.

use cargo_cgp_error_processing::rewrite::ComponentNameMap;
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::emitter::{
    DiagnosticResolver, DiagnosticResolverComponent, HasDiagnosticType, Resolution,
    ResolveOrRewrite, RestatesCgpImplMisuse, restates_rejected_derive,
};
use crate::resolve::ResolveCtx;
use crate::resolve::cache::ResolveCache;

/// Asks the resolver's anchors ([`ResolveOrRewrite::resolve_or_rewrite`]), and drops a failure that
/// restates a misused `#[cgp_impl]` header or a rejected derive.
#[cgp_impl(new ResolveThroughAnchors)]
#[uses(ResolveOrRewrite, RestatesCgpImplMisuse)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl<'tcx> DiagnosticResolver<TyCtxt<'tcx>> {
    fn resolve_diagnostic(
        &self,
        #[implicit] names: &ComponentNameMap,
        #[implicit] resolve_cache: &ResolveCache,
        #[implicit] rejected_variant_spans: &Vec<Span>,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &mut DiagInner,
    ) -> Resolution {
        let cx = tcx.map(|tcx| ResolveCtx {
            tcx,
            cache: resolve_cache,
        });
        match self.resolve_or_rewrite(cx, diag, names, |resolved| {
            self.restates_cgp_impl_misuse(resolved)
        }) {
            Resolution::Resolved(failure)
                if restates_rejected_derive(tcx, rejected_variant_spans, &failure.resolved) =>
            {
                Resolution::Drop
            }
            resolution => resolution,
        }
    }
}
