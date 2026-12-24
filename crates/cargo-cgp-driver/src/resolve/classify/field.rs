//! Inspecting the struct a `HasField` bound lands on, and its `Deref` chain.

use cargo_cgp_facts::{
    FieldBound, FieldBoundReader, FieldBoundReaderComponent, HasDefIdType, HasFieldBoundType,
    HasTraitRefType, HasTyType,
};
use cargo_cgp_fields::FieldIssue;
use cargo_cgp_item_names::{CGP_FIELD_CRATE, HAS_FIELD_TRAIT};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, is_cgp_item};

/// Bound on how far the `Deref` chain is followed when looking for a field, so a cyclic `Deref`
/// (`A: Deref<Target = B>`, `B: Deref<Target = A>`) cannot make the search loop.
const MAX_DEREF: u32 = 16;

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

/// Classify why the `HasField` bound on `owner` for `field` is unmet: whether `owner` genuinely
/// lacks the field, carries it directly (so only the `HasField` impl or its type is at fault), or
/// reaches it only through a `Deref` target the derive does not cross.
pub fn field_issue<'tcx>(tcx: TyCtxt<'tcx>, owner: Ty<'tcx>, field: &str) -> FieldIssue {
    if adt_has_field(owner, field) {
        return FieldIssue::Present;
    }
    let mut current = owner;
    for _ in 0..MAX_DEREF {
        let Some(target) = deref_target(tcx, current) else {
            break;
        };
        if adt_has_field(target, field) {
            return FieldIssue::PresentViaDeref {
                target: target.to_string(),
            };
        }
        current = target;
    }
    FieldIssue::Missing
}

/// The declared type of `ty`'s named field `field`, as a display string, or `None` when `ty` is
/// not a struct or has no such field. Read from the struct's `DefId` with the type's own generic
/// arguments substituted, so a same-named struct in another module is never queried and a generic
/// context's field type is instantiated correctly.
pub fn field_type<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, field: &str) -> Option<String> {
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
    Some(tcx.erase_and_anonymize_regions(field_ty).to_string())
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

/// Whether `ty` is a struct whose fields are named, the only shape whose fields a `Symbol!` tag can
/// name and a named field can be added to: not an enum, a tuple or unit struct, or a non-ADT.
pub fn has_named_fields(ty: Ty<'_>) -> bool {
    matches!(
        ty.kind(),
        ty::Adt(def, _) if def.is_struct() && def.non_enum_variant().ctor_kind().is_none()
    )
}

/// The `Deref::Target` of `ty`, read straight from the concrete `impl Deref for ty` rather than by
/// normalizing a projection, so it needs no inference context. Returns `None` when `ty` has no
/// matching `Deref` impl. Matches the impl by its `Self` type, so a generic `Deref` impl whose
/// `Self` is not exactly `ty` is skipped, sufficient for the concrete contexts a check targets.
fn deref_target<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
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
