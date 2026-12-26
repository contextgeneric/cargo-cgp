//! Finding a provider impl whose `#[cgp_impl]` header names the consumer trait, and reading its
//! requirements.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    HasDefIdType, HasObligationType, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    ProjectionMismatch,
};
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cargo_cgp_providers::{MisdirectedImplFinder, MisdirectedImplFinderComponent};
use cargo_cgp_rustc_components::{consumer_provider_trait, is_provider_trait};
use cargo_cgp_rustc_exprs::lower_hir_ty;
use cargo_cgp_rustc_handle::{HasTcx, byte_range, trait_ref_outside_binder};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_solver::{
    fresh_impl_ref, impl_accepts, read_where_clause, unmet_projection, written_order_clauses,
};
use cargo_cgp_walk::{MisdirectedImplReader, MisdirectedImplReaderComponent};
use cgp::prelude::*;
use rustc_hir as hir;
use rustc_hir::def::{DefKind, Res};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode, Unnormalized};
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// The requirements the provider of `provider_ref` states in an impl it wrote with the component's
/// consumer trait in its `#[cgp_impl]` header, the mistake `[CGP-E032]` reports: that impl's
/// clauses, in written order and region-erased, with its context parameter set to the obligation's
/// context and its other parameters to what the provider's type gives them, or else the component's
/// arguments where the header writes the parameter alone, as `T` in `CanShow<T>`. A clause on any
/// other parameter is left out.
///
/// Such an impl gives the provider no provider-trait impl, so the obligation fails as if the
/// provider were not one, which is a consequence of the header. But the impl still states what the
/// provider needs from the context, and a need that fails is a mistake of its own, such as a field
/// the context lacks, that would remain once the header is fixed. `None` when `provider_ref` is not
/// a provider-trait obligation on a local provider struct, when the provider implements the
/// provider trait itself, or when it has no such impl, or several. An impl for another instance of
/// the provider's type counts for neither, and so does one whose header plainly writes other
/// arguments than the component's, as `CanShow<u8>` does for `u16`.
///
/// Precondition: `provider_ref` holds no lifetime that a `for<'a>` around it introduces, since the
/// clauses would keep that lifetime in the context, and the solver panics on it.
pub fn misdirected_impl_clauses<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_ref: ty::TraitRef<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    // The structural checks run before the trait lookups, since the walk asks this of every node.
    let provider = tcx.erase_and_anonymize_regions(provider_ref.self_ty());
    let provider_did = provider.ty_adt_def()?.did();
    if !provider_did.is_local() || !is_provider_trait(tcx, provider_ref.def_id) {
        return None;
    }
    // A provider trait's arguments are its lifetimes, the context, then the component's own types,
    // so the context is the first type argument after `Self`.
    let context = provider_ref.args.types().nth(1)?;
    if tcx.erase_and_anonymize_regions(context) == provider {
        return None;
    }
    // An impl of the provider trait for another instance, as for `GreetWith<u16>` beside
    // `GreetWith<u8>`, gives this one nothing.
    let mut own_impls = tcx.all_impls(provider_ref.def_id);
    if own_impls.any(|impl_did| {
        is_impl_for(tcx, impl_did, provider_did) && impl_accepts(tcx, impl_did, 0, provider)
    }) {
        return None;
    }

    let mut found = misdirected_impls(tcx, provider_ref);
    let local = found.next()?;
    if found.next().is_some() {
        return None;
    }

    let impl_did = local.to_def_id();
    let given = arguments_of_params(tcx, local, provider_ref);
    let args = args_for_provider(tcx, impl_did, provider, context, &given)?;
    Some(
        written_order_clauses(tcx, impl_did, args)
            .into_iter()
            .map(|clause| tcx.erase_and_anonymize_regions(clause.skip_norm_wip()))
            .filter(|clause| !clause.has_param())
            .collect(),
    )
}

/// The arguments of the impl `impl_did` for the provider `provider` and the context `context`,
/// without their lifetimes, or `None` when it is no impl for the two. A parameter that they do not
/// settle has its type in `given`, and stands for itself without one.
fn args_for_provider<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: DefId,
    provider: Ty<'tcx>,
    context: Ty<'tcx>,
    given: &[(DefId, Ty<'tcx>)],
) -> Option<ty::GenericArgs<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let (settled, impl_ref) = fresh_impl_ref(&infcx, impl_did);
    let (cause, env) = (ObligationCause::dummy(), ty::ParamEnv::empty());
    let own_type = ocx.normalize(&cause, env, Unnormalized::new_wip(impl_ref.self_ty()));
    let mut params = tcx.generics_of(impl_did).own_params.iter();
    let context_param = params.find(|param| is_context_param(param))?;
    let own_context = settled.type_at(context_param.index as usize);
    ocx.eq(&cause, env, own_context, context).ok()?;
    ocx.eq(&cause, env, own_type, provider).ok()?;
    if !ocx.try_evaluate_obligations().no_errors() {
        return None;
    }
    Some(ty::GenericArgs::for_item(tcx, impl_did, |param, _| {
        let settled = infcx.deeply_resolve_ignoring_regions(settled[param.index as usize]);
        if !settled.has_non_region_infer() {
            return tcx.erase_and_anonymize_regions(settled);
        }
        match given.iter().find(|(of, _)| *of == param.def_id) {
            Some((_, ty)) => tcx.erase_and_anonymize_regions(*ty).into(),
            None => tcx.mk_param_from_def(param),
        }
    }))
}

/// The type parameters of the impl `local` that its header writes alone as an argument of the
/// trait, each with the type that `provider_ref` has in that place. The arguments of the header are
/// read from the source, since the compiler drops those that the consumer trait does not take.
fn arguments_of_params<'tcx>(
    tcx: TyCtxt<'tcx>,
    local: LocalDefId,
    provider_ref: ty::TraitRef<'tcx>,
) -> Vec<(DefId, Ty<'tcx>)> {
    header_arguments(tcx, local, provider_ref)
        .into_iter()
        .filter_map(|(written, ty)| Some((written.as_generic_param()?.0, ty)))
        .collect()
}

/// The types that the header of the impl `local` writes as arguments of its trait, the context
/// first, each with the type that `provider_ref` has in that place.
fn header_arguments<'tcx>(
    tcx: TyCtxt<'tcx>,
    local: LocalDefId,
    provider_ref: ty::TraitRef<'tcx>,
) -> Vec<(&'tcx hir::Ty<'tcx>, Ty<'tcx>)> {
    let hir::ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
        return Vec::new();
    };
    let header = imp
        .of_trait
        .and_then(|of| of.trait_ref.path.segments.last());
    // Both lists start with the context, after `Self`.
    header.map_or(Vec::new(), |segment| {
        written_types(segment)
            .zip(provider_ref.args.types().skip(1))
            .collect()
    })
}

/// The types among the arguments that the program writes at `segment`.
fn written_types<'tcx>(
    segment: &'tcx hir::PathSegment<'tcx>,
) -> impl Iterator<Item = &'tcx hir::Ty<'tcx>> {
    let written = segment.args().args.iter();
    written.filter_map(|argument| match argument {
        hir::GenericArg::Type(ty) => Some(ty.as_unambig_ty()),
        _ => None,
    })
}

/// Whether the source shows that the type `written` in an impl is another one than `ty`, whatever
/// the impl's own parameters are.
///
/// A type that [`lower_hir_ty`] reads is compared as a whole, with its constants, and an alias as
/// the type that it stands for. It reads none with a parameter of the impl, an associated type, or
/// an array in it. In such a type, the parts are compared on their own: primitives, structs, enums,
/// unions, references, and tuples. A part of any other form may be the same, so it does not count,
/// and neither does a constant beside it or one parameter with itself in two places. Lifetimes are
/// never compared.
fn is_plainly_other<'tcx>(tcx: TyCtxt<'tcx>, written: &hir::Ty<'tcx>, ty: Ty<'tcx>) -> bool {
    let is_settled = |ty: Ty<'_>| !ty.has_aliases() && !ty.has_param() && !ty.has_infer();
    if let Some(whole) = lower_hir_ty(tcx, written)
        && is_settled(whole)
        && is_settled(ty)
    {
        return whole != tcx.erase_and_anonymize_regions(ty);
    }
    if ty.primitive_symbol().is_none()
        && !matches!(ty.kind(), ty::Adt(..) | ty::Ref(..) | ty::Tuple(_))
    {
        return false;
    }
    match written.kind {
        hir::TyKind::Path(hir::QPath::Resolved(None, path)) => match path.res {
            Res::PrimTy(primitive) => ty.primitive_symbol() != Some(primitive.name()),
            Res::Def(DefKind::Struct | DefKind::Enum | DefKind::Union, did) => {
                let ty::Adt(def, args) = ty.kind() else {
                    return true;
                };
                let written = path.segments.last().into_iter().flat_map(written_types);
                def.did() != did
                    || written
                        .zip(args.types())
                        .any(|(written, ty)| is_plainly_other(tcx, written, ty))
            }
            _ => false,
        },
        hir::TyKind::Ref(_, written, written_mutability) => match ty.kind() {
            ty::Ref(_, ty, mutability) => {
                written_mutability != mutability || is_plainly_other(tcx, written, ty)
            }
            _ => true,
        },
        hir::TyKind::Tup(written) => match ty.kind() {
            ty::Tuple(types) => {
                let mut pairs = written.iter().zip(types.iter());
                written.len() != types.len()
                    || pairs.any(|(written, ty)| is_plainly_other(tcx, written, ty))
            }
            _ => true,
        },
        _ => false,
    }
}

/// Whether `param` is the context parameter that `#[cgp_impl]` inserts.
fn is_context_param(param: &ty::GenericParamDef) -> bool {
    matches!(param.kind, ty::GenericParamDefKind::Type { .. })
        && param.name.as_str() == CGP_IMPL_CONTEXT_PARAM
}

/// The first impl that a `#[cgp_impl]` wrote for the provider of `provider_ref` with the
/// component's consumer trait in its header, whatever parameters the impl has beside the context.
/// The impl is for the provider itself, with some arguments for its own parameters. The header may
/// not plainly write other arguments than those of `provider_ref`. `None` when `provider_ref` is on
/// no provider trait, or on no struct, enum, or union.
pub fn misdirected_impl<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_ref: ty::TraitRef<'tcx>,
) -> Option<LocalDefId> {
    if !is_provider_trait(tcx, provider_ref.def_id) {
        return None;
    }
    misdirected_impls(tcx, provider_ref).next()
}

/// The impls that `#[cgp_impl]` wrote for the type that `provider_ref` is on, with some types for
/// their own parameters, and with the consumer trait paired with its provider trait in their
/// header. One is left out when its header [plainly writes](is_plainly_other) an argument that is
/// another one than that of `provider_ref`. The contexts are not compared.
fn misdirected_impls<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_ref: ty::TraitRef<'tcx>,
) -> impl Iterator<Item = LocalDefId> {
    let provider = provider_ref.self_ty();
    let provider_did = provider.ty_adt_def().map(|def| def.did());
    local_trait_impls(tcx).filter(move |local| {
        let impl_did = local.to_def_id();
        provider_did.is_some_and(|did| is_impl_for(tcx, impl_did, did))
            && names_consumer_trait(tcx, impl_did, provider_ref.def_id)
            && impl_accepts(tcx, impl_did, 0, provider)
            && !header_arguments(tcx, *local, provider_ref)
                .into_iter()
                .skip(1)
                .any(|(written, ty)| is_plainly_other(tcx, written, ty))
    })
}

/// Whether the impl `impl_did` is for the struct, enum, or union `provider_did`, with any
/// arguments. The impls that a component's macro writes for every context are for a type parameter.
fn is_impl_for(tcx: TyCtxt<'_>, impl_did: DefId, provider_did: DefId) -> bool {
    let self_type = tcx.type_of(impl_did).skip_binder();
    self_type
        .ty_adt_def()
        .is_some_and(|def| def.did() == provider_did)
}

/// Whether the trait impl `impl_did` has the context parameter that `#[cgp_impl]` inserts, and is
/// of the consumer trait paired with `provider_trait`.
fn names_consumer_trait(tcx: TyCtxt<'_>, impl_did: DefId, provider_trait: DefId) -> bool {
    let mut params = tcx.generics_of(impl_did).own_params.iter();
    params.any(is_context_param) && {
        let header = tcx.impl_trait_ref(impl_did).skip_binder().def_id;
        consumer_provider_trait(tcx, header) == Some(provider_trait)
    }
}

/// Reads the clauses of the impl, as [`misdirected_impl_clauses`] does.
#[cgp_impl(new ReadMisdirectedClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl<'tcx> MisdirectedImplReader {
    fn misdirected_obligations(&self, obligation: Obligation) -> Option<Vec<Obligation>> {
        let provider_ref = trait_ref_outside_binder(self.tcx(), obligation);
        let clauses = misdirected_impl_clauses(self.tcx(), provider_ref)?;
        let infcx = self
            .tcx()
            .infer_ctxt()
            .build(TypingMode::non_body_analysis());
        let ocx = ObligationCtxt::new(&infcx);
        let bounds = clauses
            .into_iter()
            .filter_map(|clause| read_where_clause(&ocx, Unnormalized::new_wip(clause)));
        Some(bounds.collect())
    }

    fn misdirected_mismatch(&self, obligation: Obligation) -> Option<ProjectionMismatch> {
        let provider_ref = trait_ref_outside_binder(self.tcx(), obligation);
        let clauses = misdirected_impl_clauses(self.tcx(), provider_ref)?;
        unmet_projection(self.tcx(), clauses)
    }
}

/// Finds the impl, as [`misdirected_impl`] does, and gives the place of its item.
#[cgp_impl(new FindMisdirectedImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> MisdirectedImplFinder {
    fn misdirected_impl(&self, parent: TraitRef) -> Option<ByteRange> {
        let tcx = self.tcx();
        misdirected_impl(tcx, parent).map(|local| byte_range(tcx.hir_expect_item(local).span))
    }
}
