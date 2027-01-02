//! Reading whether the return of a method is `Copy`, and which bounds would make it so.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_getters::{
    CopiedReturn, CopyAnswer, HasCopiedReturnType, MissingCopy, ReturnCopyChecker,
    ReturnCopyCheckerComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes};
use cargo_cgp_rustc_solver::{holds_in, holds_under};
use cgp::prelude::*;
use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeSuperVisitable as _, TypeVisitable as _, TypeVisitableExt as _,
    TypeVisitor, Upcast as _,
};
use rustc_span::def_id::DefId;

use crate::written_type::written_on_self;

/// Asks the trait solver for the lang item `Copy`, first with the impl's bounds, and then with a
/// bound added on each part of the type that the trait leaves open. Without that item, nothing is
/// told apart, so every type counts as `Copy`.
#[cgp_impl(new AskSolverForReturn)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCopiedReturnType.{open CopiedReturn, open CopyAnswer},
)]
impl<'tcx> ReturnCopyChecker {
    fn return_copy(&self, copied: CopiedReturn) -> CopyAnswer {
        let tcx = self.tcx();
        let Some(copy) = tcx.lang_items().copy_trait() else {
            return CopyAnswer::Copies;
        };
        if holds_under(tcx, bound(tcx, copy, output(tcx, copied.body)), copied.body) {
            return CopyAnswer::Copies;
        }
        let missing = missing_bounds(tcx, copy, copied.method);
        if missing.is_empty() {
            return CopyAnswer::Never;
        }
        let trait_did = tcx.parent(copied.method);
        let missing = missing.into_iter();
        CopyAnswer::WithBounds(missing.map(|ty| missing_copy(tcx, trait_did, ty)).collect())
    }
}

/// The bound `ty: Copy`, where `copy` is that trait.
fn bound<'tcx>(tcx: TyCtxt<'tcx>, copy: DefId, ty: Ty<'tcx>) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(ty::TraitRef::new(tcx, copy, [ty])).upcast(tcx)
}

/// The type that `method` returns, over its own parameters and without the lifetimes that a call
/// chooses.
fn output(tcx: TyCtxt<'_>, method: DefId) -> Ty<'_> {
    let sig = tcx.fn_sig(method).instantiate_identity().skip_norm_wip();
    tcx.instantiate_bound_regions_with_erased(sig).output()
}

/// The types that have to be `Copy` for the return of `method` to be so, among those that its trait
/// leaves open and does not bound. It is empty when no bound on them is enough.
///
/// Postcondition: the return is `Copy` with a bound on each of them, and not with one left out.
fn missing_bounds<'tcx>(tcx: TyCtxt<'tcx>, copy: DefId, method: DefId) -> Vec<Ty<'tcx>> {
    let output = output(tcx, method);
    let is_enough = |bounded: &[Ty<'tcx>]| {
        let added = bounded.iter().map(|&ty| bound(tcx, copy, ty).upcast(tcx));
        let param_env = tcx.param_env(method).extend(tcx, added);
        holds_in(tcx, bound(tcx, copy, output), param_env)
    };
    let mut open = OpenTypes { found: Vec::new() };
    output.visit_with(&mut open);
    let mut needed = open.found;
    if !is_enough(&needed) {
        return Vec::new();
    }
    for ty in needed.clone() {
        let others: Vec<Ty<'tcx>> = needed.iter().copied().filter(|&of| of != ty).collect();
        if is_enough(&others) {
            needed = others;
        }
    }
    needed
}

/// The bound that `trait_did` lacks on `ty`, one of the types that it leaves open.
fn missing_copy<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_did: DefId,
    ty: Ty<'tcx>,
) -> MissingCopy<RustcFactTypes<'tcx>> {
    match ty.kind() {
        ty::Alias(_, alias)
            if let ty::AliasTyKind::Projection { def_id } = alias.kind
                && tcx.parent(def_id) == trait_did =>
        {
            MissingCopy::<RustcFactTypes<'tcx>>::OwnType(def_id)
        }
        _ => MissingCopy::<RustcFactTypes<'tcx>>::Of(written_on_self(tcx, ty)),
    }
}

/// Collects the types that a definition leaves open: each type parameter, and each associated type
/// of one, as a whole.
struct OpenTypes<'tcx> {
    found: Vec<Ty<'tcx>>,
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for OpenTypes<'tcx> {
    fn visit_ty(&mut self, ty: Ty<'tcx>) {
        let is_open = matches!(ty.kind(), ty::Param(_) | ty::Alias(..)) && ty.has_param();
        if !is_open {
            ty.super_visit_with(self);
        } else if !self.found.contains(&ty) {
            self.found.push(ty);
        }
    }
}
