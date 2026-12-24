//! The passes over the diagnostics that name resolution reported.
//!
//! The session owns the emitter's context, and a pass reaches only the diagnostics that its output
//! buffered ([`with_registered_buffer`](crate::emitter::with_registered_buffer)). So the passes ask
//! the compiler, and word what they find, through the compiler's context, with the same planners as
//! the emitter's contexts.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/program.md`.

use cargo_cgp_plan::ClassPlannerComponent;
use cargo_cgp_wiring_names::UnresolvedWiringName;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

use crate::emitter::{
    ReshapeNameResolutionErrors as _, ReshapeUseTypeMisspellings as _,
    drop_generated_name_suggestions,
};
use crate::resolve::RustcCx;
use crate::resolve::cache::ResolveCache;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        ClassPlannerComponent: SharedWordings,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        ClassPlannerComponent: UnresolvedWiringName,
    }
}

/// Reshape what name resolution reported: the names of the wiring that do not resolve, the
/// misspelled `#[use_type]` imports, and the suggestions that name what a macro generated.
///
/// Precondition: name resolution is over, so that the wiring its errors sit in can be read back.
pub fn run_after_expansion(tcx: TyCtxt<'_>) {
    let cache = ResolveCache::new();
    let cx = RustcCx { tcx, cache: &cache };
    cx.reshape_name_resolution_errors();
    cx.reshape_use_type_misspellings();
    drop_generated_name_suggestions(tcx);
}
