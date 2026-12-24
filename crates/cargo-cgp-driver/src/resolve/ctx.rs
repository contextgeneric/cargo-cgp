//! The values every anchor and walk step takes together: the compiler handle and the cache.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/architecture.md`. A `TyCtxt` exists only
//! inside the emitter's `ty::tls::with_opt` closure, while the cache lives on the emitter for the
//! whole compilation, so the context is built per diagnostic inside that closure and borrows the
//! cache rather than owning it.

use cargo_cgp_cause::{
    CauseReconcilerComponent, DataStateRecognizerComponent, FieldlessVariantNamerComponent,
    FixClearerComponent, LeafTypeProviderComponent, StepOmitterComponent,
    UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_error_processing::SharedWordings;
use cargo_cgp_leaf::Leaf;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

use crate::resolve::cache::ResolveCache;

/// The compiler handle and the per-compilation [`ResolveCache`], threaded as one value through the
/// anchors and the walk, and the context that merges the causes they find. A detector that never
/// reads the cache takes the `TyCtxt` alone.
#[derive(Clone, Copy)]
pub struct ResolveCtx<'a, 'tcx> {
    /// The compiler handle, valid only inside the emitter's `ty::tls::with_opt` closure.
    pub tcx: TyCtxt<'tcx>,
    /// The cache the emitter keeps for the whole compilation.
    pub cache: &'a ResolveCache,
}

delegate_components! {
    <'a, 'tcx> ResolveCtx<'a, 'tcx> {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FieldlessVariantNamerComponent,
            FixClearerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

check_components! {
    <'a, 'tcx> ResolveCtx<'a, 'tcx> {
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FieldlessVariantNamerComponent,
            FixClearerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
        ]: Leaf,
    }
}
