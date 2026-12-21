//! The type of a call by path, and the turbofish arguments it writes.

use rustc_hir::def::{CtorKind, CtorOf, DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, QPath};
use rustc_middle::ty::{self, GenericArgs, Ty, Unnormalized};
use rustc_span::DUMMY_SP;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use super::ExprTyper;
use crate::resolve::query::{lower_hir_ty, peel_hir_refs, unify_call_inputs};

impl<'tcx> ExprTyper<'_, 'tcx> {
    /// The type of a call: a function or a tuple constructor named by path
    /// ([`path_call_ty`](Self::path_call_ty)), or a type-relative call (`App::new()`,
    /// [`type_relative_call_ty`](Self::type_relative_call_ty)).
    pub(super) fn call_ty(&self, callee: &Expr<'tcx>, args: &[Expr<'tcx>]) -> Option<Ty<'tcx>> {
        match callee.kind {
            ExprKind::Path(QPath::Resolved(None, path)) => self.path_call_ty(path, args),
            ExprKind::Path(QPath::TypeRelative(qself, segment)) => {
                let self_ty = lower_hir_ty(self.tcx(), peel_hir_refs(qself))?;
                self.type_relative_call_ty(callee.hir_id, self_ty, segment.ident.name, args)
            }
            _ => None,
        }
    }

    /// The declared output of a call to a function or a tuple constructor named by path, generic
    /// or not, normalized: the callee's parameters start as fresh variables, the turbofish fills
    /// those it writes, and each argument the typer reads is unified with its declared input.
    fn path_call_ty(&self, path: &hir::Path<'tcx>, args: &[Expr<'tcx>]) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let Res::Def(kind @ (DefKind::Fn | DefKind::AssocFn | DefKind::Ctor(_, CtorKind::Fn)), did) =
            path.res
        else {
            return None;
        };
        let item_args = self.infcx.fresh_args_for_item(DUMMY_SP, did);
        let ocx = ObligationCtxt::new(self.infcx);
        // A constructor's arguments are its type's, written on the type's segment or, for a
        // variant, on the variant's; a function's are its own, on the last segment.
        let (owner, segment_args) = match kind {
            DefKind::Ctor(CtorOf::Struct, _) => (tcx.parent(did), path.segments.last()?.args),
            DefKind::Ctor(CtorOf::Variant, _) => (
                tcx.parent(tcx.parent(did)),
                path.segments
                    .iter()
                    .rev()
                    .take(2)
                    .find_map(|segment| segment.args),
            ),
            _ => (did, path.segments.last()?.args),
        };
        self.eq_written_args(&ocx, owner, item_args, segment_args);
        let sig = unify_call_inputs(&ocx, did, item_args, args, 0, |arg| self.ty(arg));
        // A projection in the output (`H::Item`) reduces once its arguments are known, as typeck
        // gives it; one that cannot reduce yet stays a variable.
        let output = ocx.normalize(
            &ObligationCause::dummy(),
            ty::ParamEnv::empty(),
            Unnormalized::new_wip(sig.output()),
        );
        let _ = ocx.try_evaluate_obligations();
        Some(tcx.erase_and_anonymize_regions(self.resolve(output)))
    }

    /// Unify each type argument that `segment_args` writes with the matching explicit parameter
    /// of `owner` in `item_args`. An inferred argument (`_`) and a const argument stay unknown.
    pub(super) fn eq_written_args(
        &self,
        ocx: &ObligationCtxt<'_, 'tcx>,
        owner: DefId,
        item_args: GenericArgs<'tcx>,
        segment_args: Option<&hir::GenericArgs<'tcx>>,
    ) {
        let tcx = self.tcx();
        let Some(segment_args) = segment_args else {
            return;
        };
        let explicit = tcx
            .generics_of(owner)
            .own_params
            .iter()
            .filter(|param| !matches!(param.kind, ty::GenericParamDefKind::Lifetime))
            .filter(|param| !param.kind.is_synthetic());
        let written = segment_args
            .args
            .iter()
            .filter(|arg| !matches!(arg, hir::GenericArg::Lifetime(_)));
        for (param, arg) in explicit.zip(written) {
            if let hir::GenericArg::Type(written) = arg
                && let ty::GenericParamDefKind::Type { .. } = param.kind
                && let Some(written) = lower_hir_ty(tcx, written.as_unambig_ty())
            {
                let _ = ocx.eq(
                    &ObligationCause::dummy(),
                    ty::ParamEnv::empty(),
                    item_args.type_at(param.index as usize),
                    written,
                );
            }
        }
    }
}
