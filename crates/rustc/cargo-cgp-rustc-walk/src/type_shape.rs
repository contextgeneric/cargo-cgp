//! What a type is made of, as facts.

use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasTyType};
use cargo_cgp_walk::{
    FieldHolderRecognizer, FieldHolderRecognizerComponent, ObligationComparer,
    ObligationComparerComponent, ObligationMeasurer, ObligationMeasurerComponent, TypeHeadReader,
    TypeHeadReaderComponent,
};
use cgp::prelude::*;
use rustc_data_structures::fx::FxHashMap;
use rustc_middle::ty::{
    self, GenericArg, Ty, TyCtxt, TypeSuperVisitable as _, TypeVisitable, TypeVisitor,
};
use rustc_span::def_id::DefId;

/// Reads the definition off the compiler's type.
#[cgp_impl(new ReadAdtHead)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasDefIdType.{DefId = DefId})]
impl<'tcx> TypeHeadReader {
    fn type_head(&self, ty: Ty) -> Option<DefId> {
        ty.ty_adt_def().map(|adt| adt.did())
    }
}

/// Reads the kind of the declaration, behind any number of references.
#[cgp_impl(new ReadHolderKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FieldHolderRecognizer {
    fn can_have_fields(&self, ty: Ty) -> bool {
        let declared = ty.peel_refs().ty_adt_def();
        declared.is_some_and(|adt| adt.is_struct())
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

/// Whether `later` holds the whole of `earlier`, as
/// [`is_held_in`](cargo_cgp_walk::CanCompareObligations::is_held_in) defines it. Lifetimes are left
/// out.
///
/// Each pair of distinct parts is compared once, since a type that holds one part twice at each
/// step has far more parts than distinct ones.
pub fn is_held_in<'tcx>(
    earlier: ty::PolyTraitClause<'tcx>,
    later: ty::PolyTraitClause<'tcx>,
) -> bool {
    let earlier = earlier.skip_binder().trait_ref;
    let later = later.skip_binder().trait_ref;
    let mut known = FxHashMap::default();
    earlier.def_id == later.def_id
        && earlier
            .args
            .iter()
            .zip(later.args)
            .filter(|(small, _)| small.as_region().is_none())
            .all(|(small, large)| is_part_held(small, large, &mut known))
}

/// Whether the type or constant `large` holds `small`: in one of its parts, or by a form of the
/// same kind whose parts hold those of `small`, each the one in its place.
fn is_part_held<'tcx>(
    small: GenericArg<'tcx>,
    large: GenericArg<'tcx>,
    known: &mut FxHashMap<(GenericArg<'tcx>, GenericArg<'tcx>), bool>,
) -> bool {
    if small == large {
        return true;
    }
    if let Some(found) = known.get(&(small, large)) {
        return *found;
    }
    let parts = parts_of(large);
    let found = parts.iter().any(|part| is_part_held(small, *part, known)) || {
        let own = parts_of(small);
        is_same_form(small, large)
            && own.len() == parts.len()
            && own
                .iter()
                .zip(&parts)
                .all(|(small, large)| is_part_held(*small, *large, known))
    };
    known.insert((small, large), found);
    found
}

/// Whether two types that are not equal differ in their parts alone. A type that has parts and
/// more, such as a trait object or a closure, is compared as a whole, which gives `false` here.
fn is_same_form<'tcx>(a: GenericArg<'tcx>, b: GenericArg<'tcx>) -> bool {
    let (Some(a), Some(b)) = (a.as_type(), b.as_type()) else {
        return false;
    };
    match (a.kind(), b.kind()) {
        (ty::Adt(a, _), ty::Adt(b, _)) => a == b,
        (ty::Ref(_, _, a), ty::Ref(_, _, b)) | (ty::RawPtr(_, a), ty::RawPtr(_, b)) => a == b,
        (ty::Tuple(_), ty::Tuple(_))
        | (ty::Slice(_), ty::Slice(_))
        | (ty::Array(..), ty::Array(..))
        | (ty::FnPtr(..), ty::FnPtr(..)) => true,
        _ => false,
    }
}

/// The types and constants that `whole` holds directly, in their order.
fn parts_of<'tcx>(whole: GenericArg<'tcx>) -> Vec<GenericArg<'tcx>> {
    let mut parts = PartLister { parts: Vec::new() };
    if let Some(ty) = whole.as_type() {
        ty.super_visit_with(&mut parts);
    } else if let Some(constant) = whole.as_const() {
        constant.super_visit_with(&mut parts);
    }
    parts.parts
}

/// Lists the parts of what it visits, without those inside them.
struct PartLister<'tcx> {
    parts: Vec<GenericArg<'tcx>>,
}

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for PartLister<'tcx> {
    fn visit_ty(&mut self, ty: Ty<'tcx>) {
        self.parts.push(ty.into());
    }

    fn visit_const(&mut self, constant: ty::Const<'tcx>) {
        self.parts.push(constant.into());
    }
}

/// Compares the parts of the compiler's obligations, as [`is_held_in`] does.
#[cgp_impl(new CompareParts)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> ObligationComparer {
    fn is_held_in(&self, earlier: Obligation, later: Obligation) -> bool {
        is_held_in(earlier, later)
    }
}
