//! Whether a trait's methods can be called at a place without naming the trait.

use rustc_hir::HirId;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// Whether name resolution found `trait_did` in scope at `scope`, under whatever name it is
/// imported there.
///
/// Precondition: `scope` is a method call, or the path that a call by path names. The compiler
/// records the traits in scope for these expressions alone, so any other one gives `false`.
pub fn is_trait_in_scope(tcx: TyCtxt<'_>, scope: HirId, trait_did: DefId) -> bool {
    tcx.in_scope_traits(scope)
        .unwrap_or_default()
        .iter()
        .any(|candidate| candidate.def_id == trait_did)
}
