//! Whether a provider obligation is known well enough to confirm a fix or a leaf against.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_providers::{
    HasProviderSlotType, ProviderSlot, ProviderSlotReader, ProviderSlotReaderComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};
use rustc_span::def_id::DefId;

/// Reads the obligation's parts once it is known, as [`known_obligation`] tells.
#[cgp_impl(new ReadKnownObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasProviderSlotType.{open ProviderSlot},
)]
impl<'tcx> ProviderSlotReader {
    fn provider_slot(&self, obligation: TraitRef) -> Option<ProviderSlot> {
        let obligation = known_obligation(self.tcx(), obligation)?;
        Some(ProviderSlot {
            obligation,
            provider_trait: obligation.def_id,
            provider: obligation.self_ty(),
            // The context is the first type argument after `Self`: a component's lifetime
            // parameters sort ahead of it.
            context: obligation.args.types().nth(1),
        })
    }
}

/// `parent` with its regions erased, or `None` when it holds an inference variable, a placeholder,
/// a parameter, a projection, or an error: a fix the solver confirms against such an obligation is
/// confirmed against a guess, and a mismatch found in it may come from the guess alone.
pub fn known_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    parent: ty::TraitRef<'tcx>,
) -> Option<ty::TraitRef<'tcx>> {
    let parent = tcx.erase_and_anonymize_regions(parent);
    let unknown = parent.has_non_region_infer()
        || parent.has_placeholders()
        || parent.has_param()
        || parent.has_aliases()
        || parent.references_error();
    (!unknown).then_some(parent)
}
