//! Finding the `type` statements of the wiring, and what their keys name.
//!
//! The macro writes a statement as an impl with the bound `TypeKey<Key>: Sized`, which a `:` entry
//! lacks. In the bound, `Key` has the span that the program wrote.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, TYPE_KEY_TYPE};
use cargo_cgp_rustc_components::has_type_marker;
use cargo_cgp_rustc_handle::{RustcFactTypes, is_cgp_item, same_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_solver::projected_type;
use cargo_cgp_wiring_names::StatementKey;
use rustc_hir::{GenericArg, ItemKind, QPath, TyKind, WherePredicateKind};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};

use crate::slot::entry_key;

/// What each `type` statement names whose key is at `span`, in the order of the crate's impls.
pub fn statement_keys_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Vec<StatementKey<RustcFactTypes<'tcx>>> {
    let keys = local_trait_impls(tcx).filter_map(|local| {
        let key = key_of_statement(tcx, local)?;
        same_range(key.span, span).then(|| statement_key(tcx, local.to_def_id(), key))
    });
    keys.collect()
}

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

/// What the key `key` of the statement behind the impl `impl_did` names.
fn statement_key<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: DefId,
    key: &rustc_hir::Ty<'_>,
) -> StatementKey<RustcFactTypes<'tcx>> {
    let name = last_name(key);
    if entry_key(key).trait_did.is_some() {
        let name = name.unwrap_or_default();
        return StatementKey::<RustcFactTypes<'tcx>>::Trait { name, impl_did };
    }
    let named = key_of_bound(tcx, impl_did).map(|ty| match ty.kind() {
        ty::Alias(..) => projected_type(tcx, ty).unwrap_or(ty),
        _ => ty,
    });
    match named {
        Some(ty) if !may_be_type_key(tcx, ty) => {
            StatementKey::<RustcFactTypes<'tcx>>::OtherType { ty, name, impl_did }
        }
        _ => StatementKey::<RustcFactTypes<'tcx>>::Right,
    }
}

/// The type `Key` of the bound `TypeKey<Key>: Sized` on the impl `impl_did`.
fn key_of_bound(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<Ty<'_>> {
    let clauses = tcx.clauses_of(impl_did).clauses.iter();
    let mut bounded = clauses.filter_map(|(clause, _)| {
        let bound = clause.as_trait_clause()?.skip_binder();
        match bound.self_ty().kind() {
            ty::Adt(def, args)
                if is_cgp_item(tcx, def.did(), TYPE_KEY_TYPE, CGP_COMPONENT_CRATE) =>
            {
                Some(args.type_at(0))
            }
            _ => None,
        }
    });
    bounded.next()
}

/// Whether `ty` is the key of an abstract type, or an associated type that nothing settles, which
/// can stand for one.
fn may_be_type_key(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    match ty.kind() {
        ty::Adt(def, _) => has_type_marker(tcx, def.did()),
        ty::Alias(..) => true,
        _ => false,
    }
}

/// The last name of the path that `ty` is written as.
fn last_name(ty: &rustc_hir::Ty<'_>) -> Option<String> {
    let segment = match ty.kind {
        TyKind::TraitObject([bound], _) => bound.trait_ref.path.segments.last(),
        TyKind::Path(QPath::Resolved(_, path)) => path.segments.last(),
        TyKind::Path(QPath::TypeRelative(_, segment)) => Some(segment),
        _ => None,
    };
    segment.map(|segment| segment.ident.to_string())
}
