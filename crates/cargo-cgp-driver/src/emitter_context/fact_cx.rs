//! The context over which a stage's decision asks the compiler: its provider, and the wiring of the
//! facts that the class detectors read. The resolver's module wires the others, beside the type.

use cargo_cgp_stage::{FactCxBuilder, FactCxBuilderComponent};
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizerComponent, OrphanCandidateListerComponent, OrphanTriggerReaderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

use crate::detect::{ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition};
use crate::resolve::RustcCx;
use crate::resolve::cache::ResolveCache;

/// Builds a [`RustcCx`] over the compiler handle and the cache that the emitter's context keeps.
#[cgp_impl(new BuildRustcCx)]
impl<'a, 'tcx> FactCxBuilder<'a, TyCtxt<'tcx>> {
    type FactCx = RustcCx<'a, 'tcx>;

    fn fact_cx(
        &'a self,
        #[implicit] resolve_cache: &'a ResolveCache,
        tcx: TyCtxt<'tcx>,
    ) -> RustcCx<'a, 'tcx> {
        RustcCx {
            tcx,
            cache: resolve_cache,
        }
    }
}

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent: ListOrphanImpls,
        OrphanTriggerReaderComponent: ReadTriggerOfTableParam,
        CgpMacroSpanRecognizerComponent: RecognizeByMacroDefinition,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        OrphanCandidateListerComponent,
        OrphanTriggerReaderComponent,
        CgpMacroSpanRecognizerComponent,
    }
}
