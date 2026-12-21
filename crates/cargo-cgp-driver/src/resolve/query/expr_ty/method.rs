//! The type of a call through a name: a method call, or a type-relative call such as
//! `App::builder()`, resolved through the inherent impls and the traits in scope.

use rustc_hir::{self as hir, Expr, HirId};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_infer::traits::Obligation;
use rustc_middle::ty::fast_reject::{TreatParams, simplify_type};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode, Unnormalized};
use rustc_span::def_id::DefId;
use rustc_span::{DUMMY_SP, Symbol};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use super::ExprTyper;
use crate::resolve::query::{lower_hir_ty, unify_call_inputs};

/// A function a call by name could resolve to.
#[derive(Clone, Copy)]
enum Candidate {
    /// An associated function of an inherent impl.
    Inherent(DefId),
    /// A trait's associated function, with the trait.
    Trait { fn_did: DefId, trait_did: DefId },
}

/// How a candidate's `Self` is fixed.
#[derive(Clone, Copy)]
enum SelfFrom<'tcx> {
    /// A method call: the candidate's `self` input equals this adjusted receiver type.
    Receiver(Ty<'tcx>),
    /// A type-relative call: the candidate's `Self` is this type.
    Path(Ty<'tcx>),
}

impl<'tcx> ExprTyper<'_, 'tcx> {
    /// The output of the method call `call`, `receiver.name(args)`, whose receiver's type the typer
    /// must read whole. As in the compiler's method probe, each step of dereferencing the receiver
    /// through references is tried by value, then behind `&` and `&mut`. At each, the inherent
    /// impls' methods come before the methods of the traits in scope at the call. A trait's method
    /// applies when its `self` input takes the adjusted receiver and the trait holds for its
    /// `Self`. A candidate whose own type parameters a written turbofish fixes applies only with
    /// that many of them. The first applicable candidates decide. `None` when none applies, or the
    /// applicable ones give different outputs.
    pub(super) fn method_ty(
        &self,
        call: HirId,
        name: Symbol,
        receiver: &Expr<'tcx>,
        args: &[Expr<'tcx>],
        turbofish: &[Ty<'tcx>],
    ) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let receiver_ty = known(tcx, self.resolve(self.ty(receiver)?))?;
        let traits = trait_fns_in_scope(tcx, call, name, true);
        let mut step = receiver_ty;
        loop {
            let inherent = inherent_fns(tcx, step, name, true);
            for adjusted in [
                step,
                Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, step),
                Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, step),
            ] {
                for candidates in [&inherent, &traits] {
                    match applicable(
                        tcx,
                        candidates,
                        SelfFrom::Receiver(adjusted),
                        args,
                        turbofish,
                    ) {
                        Applicable::None => {}
                        Applicable::One(output) => return Some(output),
                        Applicable::Differ => return None,
                    }
                }
            }
            let ty::Ref(_, pointee, _) = step.kind() else {
                return None;
            };
            step = pointee;
        }
    }

    /// The output of the type-relative call `callee`, `self_ty::name(args)`, through the inherent
    /// impls of `self_ty` before the traits in scope at `callee`, as the compiler resolves such a
    /// path. `None` when no candidate applies, or the applicable ones give different outputs.
    pub(super) fn type_relative_call_ty(
        &self,
        callee: HirId,
        self_ty: Ty<'tcx>,
        name: Symbol,
        args: &[Expr<'tcx>],
    ) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let inherent = inherent_fns(tcx, self_ty, name, false);
        let traits = trait_fns_in_scope(tcx, callee, name, false);
        for candidates in [&inherent, &traits] {
            match applicable(tcx, candidates, SelfFrom::Path(self_ty), args, &[]) {
                Applicable::None => {}
                Applicable::One(output) => return Some(output),
                Applicable::Differ => return None,
            }
        }
        None
    }
}

/// `ty` erased of its regions when it holds no type or const variable, which a fresh inference
/// context could not read.
fn known<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    (!ty.has_non_region_infer()).then(|| tcx.erase_and_anonymize_regions(ty))
}

/// What the applicable candidates of one step of a lookup give.
enum Applicable<'tcx> {
    /// No candidate applies, so the lookup tries its next step.
    None,
    /// Every candidate that applies gives this output.
    One(Ty<'tcx>),
    /// Candidates that apply give different outputs, so the call is not typed.
    Differ,
}

/// The outputs of the `candidates` that apply, compared.
fn applicable<'tcx>(
    tcx: TyCtxt<'tcx>,
    candidates: &[Candidate],
    self_from: SelfFrom<'tcx>,
    args: &[Expr<'tcx>],
    turbofish: &[Ty<'tcx>],
) -> Applicable<'tcx> {
    let mut outputs = candidates
        .iter()
        .filter_map(|&candidate| candidate_output(tcx, candidate, self_from, args, turbofish));
    let Some(first) = outputs.next() else {
        return Applicable::None;
    };
    if outputs.all(|output| output == first) {
        Applicable::One(first)
    } else {
        Applicable::Differ
    }
}

/// The output of calling `candidate` with `Self` fixed by `self_from` and `args` as written, in a
/// fresh inference context: each argument the typer reads is unified with its declared input, each
/// type of a written `turbofish` with the candidate's own type parameter at its position, a
/// trait's obligation is solved, and the output is normalized. `None` when the candidate does not
/// apply, a non-empty `turbofish` does not give each of its own type parameters one type, or its
/// output keeps an unknown or does not reduce.
fn candidate_output<'tcx>(
    tcx: TyCtxt<'tcx>,
    candidate: Candidate,
    self_from: SelfFrom<'tcx>,
    args: &[Expr<'tcx>],
    turbofish: &[Ty<'tcx>],
) -> Option<Ty<'tcx>> {
    let param_env = ty::ParamEnv::empty();
    let cause = ObligationCause::dummy();
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let fn_did = match candidate {
        Candidate::Inherent(fn_did) | Candidate::Trait { fn_did, .. } => fn_did,
    };
    let fn_args = infcx.fresh_args_for_item(DUMMY_SP, fn_did);
    if !turbofish.is_empty() {
        let own_types: Vec<u32> = tcx
            .generics_of(fn_did)
            .own_params
            .iter()
            .filter(|param| {
                matches!(
                    param.kind,
                    ty::GenericParamDefKind::Type {
                        synthetic: false,
                        ..
                    }
                )
            })
            .map(|param| param.index)
            .collect();
        if own_types.len() != turbofish.len() {
            return None;
        }
        for (index, &written) in own_types.into_iter().zip(turbofish) {
            ocx.eq(&cause, param_env, fn_args.type_at(index as usize), written)
                .ok()?;
        }
    }
    // A method call's arguments follow its `self` input; a path call's arguments are every input.
    let skip = usize::from(matches!(self_from, SelfFrom::Receiver(_)));
    let sig = unify_call_inputs(&ocx, fn_did, fn_args, args, skip, |arg| {
        ExprTyper::new(&infcx).ty(arg)
    });
    match self_from {
        SelfFrom::Receiver(receiver) => {
            ocx.eq(&cause, param_env, *sig.inputs().first()?, receiver)
                .ok()?;
        }
        SelfFrom::Path(self_ty) => {
            let candidate_self = match candidate {
                Candidate::Inherent(_) => tcx
                    .type_of(tcx.parent(fn_did))
                    .instantiate(tcx, fn_args)
                    .skip_norm_wip(),
                Candidate::Trait { .. } => fn_args.type_at(0),
            };
            ocx.eq(&cause, param_env, candidate_self, self_ty).ok()?;
        }
    }
    if let Candidate::Trait { trait_did, .. } = candidate {
        let trait_ref = ty::TraitRef::from_assoc(tcx, trait_did, fn_args);
        ocx.register_obligation(Obligation::new(tcx, cause.clone(), param_env, trait_ref));
    }
    let output = ocx.normalize(&cause, param_env, Unnormalized::new_wip(sig.output()));
    if ocx.try_evaluate_obligations().has_errors() {
        return None;
    }
    let output = tcx.erase_and_anonymize_regions(infcx.deeply_resolve_ignoring_regions(output));
    if output.has_non_region_infer()
        || output.has_placeholders()
        || matches!(output.kind(), ty::Alias(..))
    {
        return None;
    }
    Some(output)
}

/// The associated functions named `name` of the inherent impls of `self_ty`: an ADT's own, or the
/// standard library's for a primitive such as `str`, only those taking `self` when `method_call`
/// holds.
fn inherent_fns<'tcx>(
    tcx: TyCtxt<'tcx>,
    self_ty: Ty<'tcx>,
    name: Symbol,
    method_call: bool,
) -> Vec<Candidate> {
    let impls: &[DefId] = match self_ty.kind() {
        ty::Adt(adt, _) => tcx.inherent_impls(adt.did()),
        _ => match simplify_type(tcx, self_ty, TreatParams::AsRigid) {
            Some(simplified) => tcx.incoherent_impls(simplified),
            None => &[],
        },
    };
    impls
        .iter()
        .flat_map(|&impl_did| fns_named(tcx, impl_did, name, method_call))
        .map(Candidate::Inherent)
        .collect()
}

/// The associated functions named `name` of the traits the compiler records in scope at `scope`,
/// only those taking `self` when `method_call` holds.
fn trait_fns_in_scope(
    tcx: TyCtxt<'_>,
    scope: HirId,
    name: Symbol,
    method_call: bool,
) -> Vec<Candidate> {
    tcx.in_scope_traits(scope)
        .unwrap_or_default()
        .iter()
        .flat_map(|candidate| {
            let trait_did = candidate.def_id;
            fns_named(tcx, trait_did, name, method_call)
                .map(move |fn_did| Candidate::Trait { fn_did, trait_did })
        })
        .collect()
}

/// The associated functions named `name` of the impl or trait `container`.
fn fns_named(
    tcx: TyCtxt<'_>,
    container: DefId,
    name: Symbol,
    method_call: bool,
) -> impl Iterator<Item = DefId> {
    tcx.associated_items(container)
        .filter_by_name_unhygienic(name)
        .filter(move |item| {
            matches!(item.kind, ty::AssocKind::Fn { has_self, .. } if has_self || !method_call)
        })
        .map(|item| item.def_id)
}

/// The types a method call's turbofish writes, as in `parse::<u16>()`, each lowered; lifetimes are
/// skipped. The empty list when the call writes none, or when one does not lower, so such a call
/// keeps its own type parameters unknown.
pub(super) fn method_turbofish<'tcx>(
    tcx: TyCtxt<'tcx>,
    segment: &hir::PathSegment<'tcx>,
) -> Vec<Ty<'tcx>> {
    let Some(args) = segment.args else {
        return Vec::new();
    };
    args.args
        .iter()
        .filter(|arg| !matches!(arg, hir::GenericArg::Lifetime(_)))
        .map(|arg| match arg {
            hir::GenericArg::Type(ty) => lower_hir_ty(tcx, ty.as_unambig_ty()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}
