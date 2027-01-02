//! The passes over the diagnostics that name resolution reported.
//!
//! The session owns the emitter's context, and a pass reaches only the diagnostics that its output
//! buffered ([`with_registered_buffer`](cargo_cgp_emitter::with_registered_buffer)). So the passes
//! ask the compiler, and word what they find, through the compiler's context, with the same
//! planners as the emitter's contexts.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/program.md`.

use cargo_cgp_emitter::drop_buffered_macro_suggestions;
use cargo_cgp_rustc_context::{RustcCache, RustcCx};
use cargo_cgp_rustc_undeclared_requirements::ReshapeUseTypeMisspellings as _;
use cargo_cgp_rustc_wiring_names::{ReshapeElidedLifetimes as _, ReshapeNameResolutionErrors as _};
use rustc_middle::ty::TyCtxt;

/// Reshape what name resolution reported: the names of the wiring that do not resolve, the provider
/// headers whose key lacks its lifetimes, the misspelled `#[use_type]` imports, and the suggestions
/// that name what a macro generated or that edit a macro's attribute.
///
/// Precondition: name resolution is over, so that the wiring its errors sit in can be read back.
pub fn run_after_expansion(tcx: TyCtxt<'_>) {
    let cache = RustcCache::default();
    let cx = RustcCx { tcx, cache: &cache };
    cx.reshape_name_resolution_errors();
    cx.reshape_elided_lifetimes();
    cx.reshape_use_type_misspellings();
    drop_buffered_macro_suggestions(tcx);
}
