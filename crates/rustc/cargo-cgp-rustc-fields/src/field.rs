//! Reading a `HasField` bound, the struct it lands on, and what that struct dereferences to.

use cargo_cgp_facts::{
    FieldBound, FieldBoundReader, FieldBoundReaderComponent, HasDefIdType, HasFieldBoundType,
    HasTraitRefType, HasTyType,
};
use cargo_cgp_fields::{
    DeclaredFieldFinder, DeclaredFieldFinderComponent, DerefTargetReader,
    DerefTargetReaderComponent, FieldOwnerFinder, FieldOwnerFinderComponent, FieldTypeReader,
    FieldTypeReaderComponent, NamedFieldsRecognizer, NamedFieldsRecognizerComponent,
};
use cargo_cgp_item_names::{CGP_FIELD_CRATE, HAS_FIELD_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_partial::builder_target;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// Recognizes `HasField` by its definition, and reads the bound's arguments.
#[cgp_impl(new ReadHasFieldBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasFieldBoundType.{open FieldBound},
)]
impl<'tcx> FieldBoundReader {
    fn field_bound(&self, bound: TraitRef) -> Option<FieldBound> {
        let tcx = self.tcx();
        is_cgp_item(tcx, bound.def_id, HAS_FIELD_TRAIT, CGP_FIELD_CRATE).then(|| FieldBound {
            trait_did: bound.def_id,
            owner: tcx.erase_and_anonymize_regions(bound.self_ty()),
            // `HasField<Tag>`: the arguments are `[Self, Tag]`.
            tag: bound.args.type_at(1),
        })
    }
}

/// The declared type of `ty`'s field `field`, with its regions erased, or `None` when `ty` is not
/// a struct or has no such field. Read from the struct's `DefId` with the type's own generic
/// arguments substituted, so a same-named struct in another module is never queried and a generic
/// context's field type is instantiated correctly.
pub fn field_type<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, field: &str) -> Option<Ty<'tcx>> {
    let ty::Adt(def, args) = ty.kind() else {
        return None;
    };
    if !def.is_struct() {
        return None;
    }
    let field_def = def
        .non_enum_variant()
        .fields
        .iter()
        .find(|f| f.name.as_str() == field)?;
    let field_ty = field_def.ty(tcx, args).skip_norm_wip();
    Some(tcx.erase_and_anonymize_regions(field_ty))
}

/// Reads the struct's declaration, as [`field_type`] does.
#[cgp_impl(new ReadFieldDeclaration)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FieldTypeReader {
    fn field_type(&self, ty: Ty, name: &str) -> Option<Ty> {
        field_type(self.tcx(), ty, name)
    }
}

/// Whether `ty` is a struct with a named field called `field`. Only a struct with named fields can
/// carry a field a `Symbol!` tag names, so an enum, a tuple struct (whose fields are keyed by
/// `Index<N>`, never by a string of their position), or a non-ADT is never a match.
fn adt_has_field(ty: Ty<'_>, field: &str) -> bool {
    match ty.kind() {
        ty::Adt(def, _) if has_named_fields(ty) => def
            .non_enum_variant()
            .fields
            .iter()
            .any(|f| f.name.as_str() == field),
        _ => false,
    }
}

/// Looks through the fields of a struct that names them.
#[cgp_impl(new SearchNamedFields)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> DeclaredFieldFinder {
    fn declares_field(&self, ty: Ty, name: &str) -> bool {
        adt_has_field(ty, name)
    }
}

/// Whether `ty` is a struct whose fields are named, the only shape whose fields a `Symbol!` tag can
/// name and a named field can be added to: not an enum, a tuple or unit struct, or a non-ADT.
pub fn has_named_fields(ty: Ty<'_>) -> bool {
    matches!(
        ty.kind(),
        ty::Adt(def, _) if def.is_struct() && def.non_enum_variant().ctor_kind().is_none()
    )
}

/// Reads the struct's kind, as [`has_named_fields`] does.
#[cgp_impl(new ReadStructKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> NamedFieldsRecognizer {
    fn has_named_fields(&self, ty: Ty) -> bool {
        has_named_fields(ty)
    }
}

/// Reads the struct off a builder's own type, as [`builder_target`] does.
#[cgp_impl(new ReadBuilderTarget)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FieldOwnerFinder {
    fn field_owner(&self, ty: Ty) -> Ty {
        builder_target(self.tcx(), ty).unwrap_or(ty)
    }
}

/// The `Deref::Target` of `ty`, read straight from the concrete `impl Deref for ty` rather than by
/// normalizing a projection, so it needs no inference context. Returns `None` when `ty` has no
/// matching `Deref` impl. Matches the impl by its `Self` type, so a generic `Deref` impl whose
/// `Self` is not exactly `ty` is skipped, sufficient for the concrete contexts a check targets.
pub fn deref_target<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let deref_trait = tcx.lang_items().deref_trait()?;
    let ty = tcx.erase_and_anonymize_regions(ty);

    for impl_did in tcx.all_impls(deref_trait) {
        let impl_self = tcx.type_of(impl_did).instantiate_identity().skip_norm_wip();
        if tcx.erase_and_anonymize_regions(impl_self) != ty {
            continue;
        }
        // The `Deref` impl's single associated type is its `Target`; its value is the target type.
        for assoc in tcx.associated_items(impl_did).in_definition_order() {
            if assoc.kind.tag() == ty::AssocTag::Type {
                let target = tcx
                    .type_of(assoc.def_id)
                    .instantiate_identity()
                    .skip_norm_wip();
                return Some(tcx.erase_and_anonymize_regions(target));
            }
        }
    }
    None
}

/// Looks for the impl for the type among those of `Deref`.
#[cgp_impl(new SearchDerefImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> DerefTargetReader {
    fn deref_target(&self, ty: Ty) -> Option<Ty> {
        deref_target(self.tcx(), ty)
    }
}
