//! What a type is made of, as facts.

use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasTyType};
use cargo_cgp_walk::{
    ObligationMeasurer, ObligationMeasurerComponent, TypeHeadReader, TypeHeadReaderComponent,
};
use cgp::prelude::*;
use rustc_data_structures::fx::FxHashMap;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeSuperVisitable as _, TypeVisitable, TypeVisitor};
use rustc_span::def_id::DefId;

/// Reads the definition off the compiler's type.
#[cgp_impl(new ReadAdtHead)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasDefIdType.{DefId = DefId})]
impl<'tcx> TypeHeadReader {
    fn type_head(&self, ty: Ty) -> Option<DefId> {
        ty.ty_adt_def().map(|adt| adt.did())
    }
}

/// How many types and constants `value` holds when it is written out in full, where a part that
/// occurs twice counts twice, and a constant's type counts too. The largest number stands for any
/// above it.
///
/// A type that holds one part twice at each of a hundred steps has more parts than could be counted
/// one by one, so the size of each distinct type is worked out once, as the compiler does for its
/// own limit on the length of a type.
pub fn written_size<'tcx>(value: impl TypeVisitable<TyCtxt<'tcx>>) -> usize {
    let mut counter = PartCounter {
        size: 0,
        sizes: FxHashMap::default(),
    };
    value.visit_with(&mut counter);
    counter.size
}

/// Counts the parts of what it visits.
struct PartCounter<'tcx> {
    size: usize,
    /// The size of each type that it has visited.
    sizes: FxHashMap<Ty<'tcx>, usize>,
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for PartCounter<'tcx> {
    fn visit_ty(&mut self, ty: Ty<'tcx>) {
        let size = if let Some(size) = self.sizes.get(&ty) {
            *size
        } else {
            let before = std::mem::replace(&mut self.size, 1);
            ty.super_visit_with(self);
            let size = std::mem::replace(&mut self.size, before);
            self.sizes.insert(ty, size);
            size
        };
        self.size = self.size.saturating_add(size);
    }

    fn visit_const(&mut self, constant: ty::Const<'tcx>) {
        self.size = self.size.saturating_add(1);
        constant.super_visit_with(self);
    }
}

/// Counts the parts of the compiler's obligation, as [`written_size`] does.
#[cgp_impl(new CountParts)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> ObligationMeasurer {
    fn written_size(&self, obligation: Obligation) -> usize {
        written_size(obligation)
    }
}
