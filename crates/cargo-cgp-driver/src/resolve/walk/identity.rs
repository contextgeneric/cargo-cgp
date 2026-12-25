//! What stands for a node of the walk, as facts.

use cargo_cgp_facts::{HasObligationType, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_walk::{
    HasFingerprintType, HasNodeKeyType, LifetimeEraser, LifetimeEraserComponent, NodeKeyBuilder,
    NodeKeyBuilderComponent, ObligationFingerprinter, ObligationFingerprinterComponent,
};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_middle::ty::{self, Ty};

use crate::resolve::node_key::{NodeKey, pred_fingerprint};

/// Erases the lifetimes, and gives those of a binder the compiler's own names.
#[cgp_impl(new EraseRegions)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> LifetimeEraser {
    fn erase_lifetimes(&self, obligation: Obligation) -> Obligation {
        self.tcx().erase_and_anonymize_regions(obligation)
    }
}

/// Hashes the obligation, as [`pred_fingerprint`] does.
#[cgp_impl(new HashObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasFingerprintType.{Fingerprint = Fingerprint},
)]
impl<'tcx> ObligationFingerprinter {
    fn fingerprint(&self, obligation: Obligation) -> Fingerprint {
        pred_fingerprint(self.tcx(), obligation)
    }
}

/// Hashes the obligation with its context, as [`NodeKey::new`] does.
#[cgp_impl(new HashNode)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasTyType.{Ty = Ty<'tcx>},
    HasNodeKeyType.{NodeKey = NodeKey},
)]
impl<'tcx> NodeKeyBuilder {
    fn node_key(&self, obligation: Obligation, context: Ty) -> NodeKey {
        NodeKey::new(self.tcx(), obligation, context)
    }
}
