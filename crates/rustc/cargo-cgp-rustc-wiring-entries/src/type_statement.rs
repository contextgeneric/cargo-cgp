//! Telling a `type` statement of a wiring table from another entry.
//!
//! The macro writes a statement as an impl with the bound `TypeKey<Key>: Sized`, which a `:` entry
//! lacks. In the bound, `Key` has the span that the program wrote.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, TYPE_KEY_TYPE};
use cargo_cgp_rustc_handle::is_cgp_item;
use rustc_hir::{GenericArg, ItemKind, QPath, TyKind, WherePredicateKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalDefId;

/// The key of the `type` statement that the impl `local` stands for, as the program writes it, or
/// `None` for another impl. The HIR alone gives it, so the key can name nothing.
pub fn key_of_statement(tcx: TyCtxt<'_>, local: LocalDefId) -> Option<&rustc_hir::Ty<'_>> {
    let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
        return None;
    };
    let mut predicates = imp.generics.predicates.iter();
    predicates.find_map(|predicate| match predicate.kind {
        WherePredicateKind::BoundPredicate(bound) => guarded_key(tcx, bound.bounded_ty),
        _ => None,
    })
}

/// The key in `TypeKey<Key>`, or `None` for another type.
fn guarded_key<'hir>(
    tcx: TyCtxt<'hir>,
    guard: &rustc_hir::Ty<'hir>,
) -> Option<&'hir rustc_hir::Ty<'hir>> {
    let TyKind::Path(QPath::Resolved(None, path)) = guard.kind else {
        return None;
    };
    if !is_cgp_item(
        tcx,
        path.res.opt_def_id()?,
        TYPE_KEY_TYPE,
        CGP_COMPONENT_CRATE,
    ) {
        return None;
    }
    let args = path.segments.last()?.args?;
    args.args.iter().find_map(|arg| match arg {
        GenericArg::Type(key) => Some(key.as_unambig_ty()),
        _ => None,
    })
}
