//! Reading an unmet extensible-data obligation, the state of the partial value that it is on, and
//! the calls that a program could make in its place.

use cargo_cgp_data::{
    DataBound, DataBoundReader, DataBoundReaderComponent, DataCall, DataOperation, FieldStepLister,
    FieldStepListerComponent, HasDataBoundType, HasDataCallType, MemberNamer, MemberNamerComponent,
    OnlyMethodNamer, OnlyMethodNamerComponent, OptionalConversionFinder,
    OptionalConversionFinderComponent, PartialCounterpartFinder, PartialCounterpartFinderComponent,
    RequiredStateReader, RequiredStateReaderComponent, SimilarVariantFinder,
    SimilarVariantFinderComponent,
};
use cargo_cgp_facts::{
    DeriveChecker, DeriveCheckerComponent, HasDefIdType, HasObligationType,
    HasProjectionMismatchType, HasTraitRefType, HasTyType, ProjectionMismatch,
};
use cargo_cgp_item_names::{
    BUILD_FIELD_DERIVE, CGP_FIELD_CRATE, CGP_FIELD_EXTRA_CRATE, EXTRACT_FIELD_DERIVE,
    EXTRACT_FIELD_TRAIT, FINALIZE_BUILD_TRAIT, FINALIZE_EXTRACT_TRAIT, FROM_VARIANT_DERIVE,
    FROM_VARIANT_TRAIT, MAPPER_ASSOC, PARTIAL_VALUE_OPERATIONS, TO_OPTIONAL_TRAIT,
    UPDATE_FIELD_TRAIT,
};
use cargo_cgp_partial::{Marker, PartialKind};
use cargo_cgp_rustc_builder_steps::builder_steps_setting;
use cargo_cgp_rustc_handle::{HasTcx, find_cgp_trait, is_cgp_item};
use cargo_cgp_rustc_spine::{decode_index, decode_symbol};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::def_id::DefId;

use crate::resolve::classify::similar_variant;
use crate::resolve::data::{is_data_trait, marker, read_partial};

/// Recognizes each operation's trait by its definition, and reads the bound's arguments.
#[cgp_impl(new ReadDataTraitBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasDataBoundType.{open DataBound, open DataOperation},
)]
impl<'tcx> DataBoundReader {
    fn data_bound(&self, bound: TraitRef) -> Option<DataBound> {
        let tcx = self.tcx();
        let trait_did = bound.def_id;
        if !is_data_trait(tcx, trait_did) {
            return None;
        }
        let is_trait = |name: &str| is_cgp_item(tcx, trait_did, name, CGP_FIELD_CRATE);
        // Each of the traits with a tag has it as the first argument after `Self`.
        let operation = if is_trait(UPDATE_FIELD_TRAIT) {
            DataOperation::UpdateField(bound.args.type_at(1))
        } else if is_trait(FINALIZE_BUILD_TRAIT) {
            DataOperation::FinalizeBuild
        } else if is_trait(EXTRACT_FIELD_TRAIT) {
            DataOperation::ExtractField(bound.args.type_at(1))
        } else if is_trait(FINALIZE_EXTRACT_TRAIT) {
            DataOperation::FinalizeExtract
        } else if is_trait(FROM_VARIANT_TRAIT) {
            DataOperation::FromVariant(bound.args.type_at(1))
        } else {
            DataOperation::Other
        };
        Some(DataBound {
            trait_did,
            owner: tcx.erase_and_anonymize_regions(bound.self_ty()),
            operation,
        })
    }
}

/// Reads the marker that the update's `Mapper` has to be.
#[cgp_impl(new ReadRequiredMapper)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl<'tcx> RequiredStateReader {
    fn required_state(&self, mismatch: &ProjectionMismatch) -> Option<Marker> {
        let tcx = self.tcx();
        (tcx.item_name(mismatch.assoc_did).as_str() == MAPPER_ASSOC)
            .then(|| marker(tcx, mismatch.expected))
    }
}

/// Searches the crate's traits for the steps, as [`builder_steps_setting`] does.
#[cgp_impl(new SearchBuilderSteps)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FieldStepLister {
    fn field_steps(&self, target: Ty, name: &str) -> Vec<String> {
        builder_steps_setting(self.tcx(), target, name)
    }
}

/// Compares the name with those that the enum declares, as [`similar_variant`] does.
#[cgp_impl(new CompareVariantNames)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> SimilarVariantFinder {
    fn similar_variant(&self, owner: Ty, name: &str) -> Option<String> {
        similar_variant(owner, name)
    }
}

/// Finds the `ToOptional` of `cgp-field-extra`.
#[cgp_impl(new FindToOptional)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasDataCallType.{open DataCall},
)]
impl<'tcx> OptionalConversionFinder {
    fn optional_conversion(&self, builder: Ty) -> Option<DataCall> {
        let tcx = self.tcx();
        let trait_did = find_cgp_trait(tcx, TO_OPTIONAL_TRAIT, CGP_FIELD_EXTRA_CRATE)?;
        let converts = ty::TraitRef::new(tcx, trait_did, [builder]);
        Some(DataCall {
            trait_did,
            obligation: ty::Binder::dummy(converts).upcast(tcx),
        })
    }
}

/// Looks the operation up in the list of those that have a counterpart on a partial value.
#[cgp_impl(new LookUpCounterpart)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasDataCallType.{open DataCall},
)]
impl<'tcx> PartialCounterpartFinder {
    fn partial_counterpart(&self, called: TraitRef) -> Option<DataCall> {
        let tcx = self.tcx();
        let (_, partial_name) = PARTIAL_VALUE_OPERATIONS
            .iter()
            .find(|(value_name, _)| is_cgp_item(tcx, called.def_id, value_name, CGP_FIELD_CRATE))?;
        let trait_did = find_cgp_trait(tcx, partial_name, CGP_FIELD_CRATE)?;
        let counterpart = ty::TraitRef::new(tcx, trait_did, called.args);
        Some(DataCall {
            trait_did,
            obligation: ty::Binder::dummy(counterpart).upcast(tcx),
        })
    }
}

/// Looks through the items of the trait.
#[cgp_impl(new SearchTraitItems)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> OnlyMethodNamer {
    fn only_method(&self, trait_did: DefId) -> Option<String> {
        let tcx = self.tcx();
        let mut methods = tcx
            .associated_items(trait_did)
            .in_definition_order()
            .filter(|item| matches!(item.kind, ty::AssocKind::Fn { .. }));
        let method = methods.next()?;
        methods
            .next()
            .is_none()
            .then(|| tcx.item_name(method.def_id).to_string())
    }
}

/// Decodes the tag as a symbol or, for a tuple field, as an index.
#[cgp_impl(new DecodeTag)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> MemberNamer {
    fn member_name(&self, tag: Ty) -> Option<String> {
        let tcx = self.tcx();
        decode_symbol(tcx, tag).or_else(|| decode_index(tcx, tag).map(|index| index.to_string()))
    }
}

/// The struct a builder `owner` builds, or `None` when `owner` is not a builder.
pub fn builder_target<'tcx>(tcx: TyCtxt<'tcx>, owner: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let partial = read_partial(tcx, owner)?;
    (partial.kind == PartialKind::Builder).then_some(partial.target)
}

/// Whether `derive` can be added to `ty`: a struct or enum the crate defines, of the kind the
/// derive accepts (`ExtractField` and `FromVariant` an enum, `BuildField` a struct, `HasFields`
/// either).
pub fn derive_applies(ty: Ty<'_>, derive: &str) -> bool {
    let ty::Adt(def, _) = ty.kind() else {
        return false;
    };
    if !def.did().is_local() {
        return false;
    }
    match derive {
        EXTRACT_FIELD_DERIVE | FROM_VARIANT_DERIVE => def.is_enum(),
        BUILD_FIELD_DERIVE => def.is_struct(),
        _ => def.is_struct() || def.is_enum(),
    }
}

/// Reads the kind of the declaration, as [`derive_applies`] does.
#[cgp_impl(new ReadDeclaredKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> DeriveChecker {
    fn derive_applies(&self, ty: Ty, derive: &str) -> bool {
        derive_applies(ty, derive)
    }
}
