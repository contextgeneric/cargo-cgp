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
use cargo_cgp_rustc_handle::{HasTcx, byte_range, trait_ref_outside_binder};
use cargo_cgp_rustc_impls::{local_trait_impls, owner_has_impl_of};
use cargo_cgp_rustc_solver::{impl_accepts, unmet_projection, written_order_clauses};
use cargo_cgp_walk::{MisdirectedImplReader, MisdirectedImplReaderComponent};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::{DefId, LocalDefId};

/// The requirements the provider of `provider_ref` states in an impl it wrote with the component's
/// consumer trait in its `#[cgp_impl]` header, the mistake `[CGP-E032]` reports: that impl's
/// clauses, in written order and region-erased, with its context parameter set to the obligation's
/// context.
///
/// Such an impl gives the provider no provider-trait impl, so the obligation fails as if the
/// provider were not one, which is a consequence of the header. But the impl still states what the
/// provider needs from the context, and a need that fails is a mistake of its own, such as a field
/// the context lacks, that would remain once the header is fixed. `None` when `provider_ref` is not
/// a provider-trait obligation on a local provider struct, when the provider implements the
/// provider trait itself, or when it has no such impl, or several.
///
/// Precondition: `provider_ref` holds no lifetime that a `for<'a>` around it introduces, since the
/// clauses would keep that lifetime in the context, and the solver panics on it.
pub fn misdirected_impl_clauses<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_ref: ty::TraitRef<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    // The structural checks run before the trait lookups, since the walk asks this of every node.
    let provider = tcx.erase_and_anonymize_regions(provider_ref.self_ty());
    let ty::Adt(provider_def, _) = provider.kind() else {
        return None;
    };
    if !provider_def.did().is_local() || !is_provider_trait(tcx, provider_ref.def_id) {
        return None;
    }
    // A provider trait's arguments are its lifetimes, the context, then the component's own types,
    // so the context is the first type argument after `Self`.
    let context = provider_ref.args.types().nth(1)?;
    if tcx.erase_and_anonymize_regions(context) == provider {
        return None;
    }
    if owner_has_impl_of(tcx, provider_ref.def_id, provider) {
        return None;
    }

    let mut found = local_trait_impls(tcx)
        .map(|local| local.to_def_id())
        .filter(|&impl_did| {
            is_misdirected_impl(tcx, impl_did, provider_ref.def_id, provider_def.did())
        });
    let impl_did = found.next()?;
    if found.next().is_some() {
        return None;
    }

    // The impl's only type parameter is its context ([`is_misdirected_impl`]), and its lifetimes
    // are erased like every obligation the walk reads.
    let args = ty::GenericArgs::for_item(tcx, impl_did, |param, _| match param.kind {
        ty::GenericParamDefKind::Lifetime => tcx.lifetimes.re_erased.into(),
        _ => context.into(),
    });
    if tcx.erase_and_anonymize_regions(tcx.type_of(impl_did).instantiate(tcx, args).skip_norm_wip())
        != provider
    {
        return None;
    }
    Some(
        written_order_clauses(tcx, impl_did, args)
            .into_iter()
            .map(|clause| tcx.erase_and_anonymize_regions(clause.skip_norm_wip()))
            .collect(),
    )
}

/// The first impl that a `#[cgp_impl]` wrote for the provider of `provider_ref` with the
/// component's consumer trait in its header, whatever parameters the impl has beside the context.
/// The impl is for the provider itself, with some arguments for its own parameters. Those of the
/// two traits are not compared. `None` when `provider_ref` is on no provider trait, or on no
/// struct, enum, or union.
pub fn misdirected_impl<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_ref: ty::TraitRef<'tcx>,
) -> Option<LocalDefId> {
    if !is_provider_trait(tcx, provider_ref.def_id) {
        return None;
    }
    let provider = provider_ref.self_ty();
    let provider_did = provider.ty_adt_def()?.did();
    local_trait_impls(tcx).find(|&local| {
        let impl_did = local.to_def_id();
        is_impl_for(tcx, impl_did, provider_did)
            && names_consumer_trait(tcx, impl_did, provider_ref.def_id)
            && impl_accepts(tcx, impl_did, 0, provider)
    })
}

/// Whether the local trait impl `impl_did` is a `#[cgp_impl]` impl on the provider `provider_did`
/// whose header names the consumer trait paired with `provider_trait`, and its context parameter is
/// its only one beside lifetimes.
fn is_misdirected_impl(
    tcx: TyCtxt<'_>,
    impl_did: DefId,
    provider_trait: DefId,
    provider_did: DefId,
) -> bool {
    let mut params = tcx.generics_of(impl_did).own_params.iter();
    params.all(|param| match param.kind {
        ty::GenericParamDefKind::Lifetime => true,
        ty::GenericParamDefKind::Type { .. } => param.name.as_str() == CGP_IMPL_CONTEXT_PARAM,
        ty::GenericParamDefKind::Const { .. } => false,
    }) && is_impl_for(tcx, impl_did, provider_did)
        && names_consumer_trait(tcx, impl_did, provider_trait)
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
    params.any(|param| {
        matches!(param.kind, ty::GenericParamDefKind::Type { .. })
            && param.name.as_str() == CGP_IMPL_CONTEXT_PARAM
    }) && {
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
        let bounds = clauses.iter().filter_map(|clause| clause.as_trait_clause());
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
