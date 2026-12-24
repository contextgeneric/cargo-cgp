//! The provider of the context over which a stage's decision asks the compiler.

use cargo_cgp_stage::{FactCxBuilder, FactCxBuilderComponent};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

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
