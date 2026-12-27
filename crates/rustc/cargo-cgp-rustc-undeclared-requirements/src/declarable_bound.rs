//! Telling whether a program can write a bound by its text, and listing what the text names.

use core::ops::ControlFlow;

use cargo_cgp_facts::{HasDefIdType, HasObligationType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_undeclared_requirements::{
    BoundDeclarationChecker, BoundDeclarationCheckerComponent, NamedItemLister,
    NamedItemListerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{
    self, BoundVariableKind, List, Ty, TyCtxt, TypeSuperVisitable as _, TypeVisitable as _,
    TypeVisitor,
};
use rustc_span::Symbol;
use rustc_span::def_id::DefId;

/// Stops at the first lifetime that the text of a bound leaves without a name, or names like one
/// around it.
struct FindUnwritableLifetime<'tcx> {
    tcx: TyCtxt<'tcx>,
    /// The names of the lifetimes that are declared around the current type.
    taken: Vec<Symbol>,
}

impl<'tcx> FindUnwritableLifetime<'tcx> {
    /// Go through `value` below a `for<…>` that binds `bound_vars`, unless a name of theirs is
    /// taken already. Only the lifetimes with a name are written there.
    fn visit_below(
        &mut self,
        bound_vars: &'tcx List<BoundVariableKind<'tcx>>,
        value: impl FnOnce(&mut Self) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let named = bound_vars.iter().filter_map(|var| match var {
            BoundVariableKind::Region(kind) => kind.get_name(self.tcx),
            _ => None,
        });
        let names: Vec<Symbol> = named.collect();
        if names.iter().any(|name| self.taken.contains(name)) {
            return ControlFlow::Break(());
        }
        let around = self.taken.len();
        self.taken.extend(names);
        let found = value(self);
        self.taken.truncate(around);
        found
    }
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for FindUnwritableLifetime<'tcx> {
    type Result = ControlFlow<()>;

    fn visit_ty(&mut self, ty: Ty<'tcx>) -> Self::Result {
        match ty.kind() {
            ty::FnPtr(signature, _) => {
                self.visit_below(signature.bound_vars(), |found| ty.super_visit_with(found))
            }
            _ => ty.super_visit_with(self),
        }
    }

    fn visit_region(&mut self, region: ty::Region<'tcx>) -> Self::Result {
        // One that a `for<…>` binds without a name is left out of the text rightly, as in
        // `fn(&u8)`.
        if region.is_bound() || region.get_name(self.tcx).is_some() {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    }
}

/// Reads the trait, and goes through the lifetimes of its arguments.
#[cgp_impl(new CheckTraitAndLifetimes)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> BoundDeclarationChecker {
    fn is_declarable(&self, obligation: Obligation, impl_did: DefId) -> bool {
        let tcx = self.tcx();
        let bound = obligation.skip_binder().trait_ref;
        if tcx.fn_trait_kind_from_def_id(bound.def_id).is_some()
            || tcx.async_fn_trait_kind_from_def_id(bound.def_id).is_some()
        {
            return false;
        }
        let params = tcx.generics_of(impl_did).own_params.iter();
        let lifetimes =
            params.filter(|param| matches!(param.kind, ty::GenericParamDefKind::Lifetime));
        let mut finder = FindUnwritableLifetime {
            tcx,
            taken: lifetimes.map(|param| param.name).collect(),
        };
        let found = finder.visit_below(obligation.bound_vars(), |finder| bound.visit_with(finder));
        found.is_continue()
    }
}

/// Goes through the types in the arguments of the trait.
#[cgp_impl(new WalkBoundArguments)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> NamedItemLister {
    fn named_items(&self, obligation: Obligation, name: Option<&str>) -> Vec<(String, DefId)> {
        let tcx = self.tcx();
        let written = |item| with_forced_trimmed_paths!(tcx.def_path_str(item));
        let bound = obligation.skip_binder().trait_ref;
        let trait_name = name.map_or_else(|| written(bound.def_id), str::to_owned);
        let mut items = vec![(trait_name, bound.def_id)];
        // The first argument is the type that the bound is on.
        for ty in bound.args.iter().skip(1).flat_map(ty::GenericArg::walk) {
            let Some(ty) = ty.as_type() else {
                continue;
            };
            let item = match ty.kind() {
                ty::Adt(definition, _) => Some(definition.did()),
                ty::Dynamic(bounds, _) => bounds.principal_def_id(),
                ty::Alias(_, alias) => match alias.kind {
                    ty::AliasTyKind::Projection { def_id } => Some(tcx.parent(def_id)),
                    _ => None,
                },
                _ => None,
            };
            items.extend(item.map(|item| (written(item), item)));
        }
        items
    }
}
