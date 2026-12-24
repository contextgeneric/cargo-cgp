//! The causes an owned `#[implicit]` read states at its getter's `ValueGetter` impl: a field that
//! is not `Copy`, and a field of another type than the argument's.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{
    BorrowShapeReader, BorrowShapeReaderComponent, HasTyType, ProjectionMismatch,
};
use cargo_cgp_fields::{CopiedFieldFix, CopiedFieldNotCopy, FieldTypeMismatch};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, CLONE_FIELD_TYPE, COPY_FIELD_TYPE, USE_CONTEXT_TYPE,
    VALUE_GETTER_TRAIT,
};
use cargo_cgp_leaf::Leaf;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, Upcast as _};
use rustc_span::sym;

use crate::resolve::classify::{builder_target, field_type};
use crate::resolve::label::render_ty;
use crate::resolve::query::{
    HasTcx, RustcFactTypes, decode_symbol, holds, is_cgp_item, projected_type,
};

/// The cause that the obligation `node` states itself for a bare owned `#[implicit]` read of a
/// field whose type is not `Copy`. Such a node is
/// `CopyField<UseContext>: ValueGetter<Context, Tag>`, and its `Value: Copy` clause is the impl's
/// only `failing` clause. The leaf names the field, and the struct that holds it or the struct a
/// builder builds. `None` for any other obligation.
///
/// The node states the cause rather than the `Copy` bound below it. That bound can sit below
/// another `Copy` impl, as `String: Copy` sits below `Option<String>: Copy`.
///
/// Postcondition: `Some` only when all of these hold:
/// - `node`'s trait is `cgp-field`'s `ValueGetter`, and its tag decodes to a field name;
/// - its `Self` is `cgp-field`'s `CopyField` with `cgp-component`'s `UseContext` as its getter;
/// - `failing` holds one clause, a `Copy` bound;
/// - that bound's type, the field's type, reduces to a type without generic parameters or
///   inference variables.
///
/// The leaf's borrow and `CloneField` facts read the field's type.
pub fn copied_field_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    node: ty::TraitRef<'tcx>,
    failing: &[ty::PolyTraitClause<'tcx>],
) -> Option<Leaf> {
    let (field, context) = owned_read(tcx, node, &[COPY_FIELD_TYPE])?;
    // The `Copy` clause alone fails. A field that the getter cannot read also fails its
    // `FieldGetter` clause, whose own walk states that cause.
    let copy = tcx.lang_items().copy_trait()?;
    let [clause] = failing else {
        return None;
    };
    let bound = clause.skip_binder().trait_ref;
    if bound.def_id != copy {
        return None;
    }
    // The clause names the field's type through the getter's `Value` projection.
    let field_ty = match bound.self_ty().kind() {
        ty::Alias(..) => projected_type(tcx, bound.self_ty())?,
        _ => bound.self_ty(),
    };
    if field_ty.has_param() || field_ty.has_non_region_infer() {
        return None;
    }
    let owner = builder_target(tcx, context).unwrap_or(context);
    let clone = tcx.lang_items().clone_trait().is_some_and(|clone| {
        holds(
            tcx,
            ty::Binder::dummy(ty::TraitRef::new(tcx, clone, [field_ty])).upcast(tcx),
        )
    });
    Some(Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
        field,
        owner: render_ty(tcx, owner),
        field_ty: render_ty(tcx, field_ty),
        fix: CopiedFieldFix {
            borrow: borrow_shape(tcx, field_ty),
            clone,
        },
    }))
}

/// The field-type mismatch that an owned `#[implicit]` read states at its getter's `Value`. The
/// argument reads a field of its own name by value, and the field has another type:
/// `<CopyField<UseContext> as ValueGetter<Context, Tag>>::Value == Expected`, or the same through
/// `CloneField<UseContext>`. The leaf is the [`Leaf::FieldTypeMismatch`] that a `HasField`
/// projection gives, on the struct that holds the field or the struct a builder builds. `None` for
/// any other mismatch.
///
/// Postcondition: `Some` only when all of these hold:
/// - the projection's trait is `cgp-field`'s `ValueGetter`, and its tag decodes to a field name;
/// - its `Self` is `cgp-field`'s `CopyField` or `CloneField` with `cgp-component`'s `UseContext`
///   as its getter;
/// - the struct declares a field of that name, whose type the leaf names.
pub fn copied_field_type_mismatch<'tcx>(
    tcx: TyCtxt<'tcx>,
    mismatch: ProjectionMismatch<RustcFactTypes<'tcx>>,
) -> Option<Leaf> {
    let (name, context) = owned_read(
        tcx,
        mismatch.trait_ref,
        &[COPY_FIELD_TYPE, CLONE_FIELD_TYPE],
    )?;
    let context = tcx.erase_and_anonymize_regions(context);
    // A builder stores the field as its marker's `Map` of the struct's own field type, so the
    // struct names the field and its type.
    let owner = builder_target(tcx, context).unwrap_or(context);
    let actual = field_type(tcx, owner, &name)?.to_string();
    let expected = mismatch.expected.to_string();
    // A required type that projects through the context's wiring keeps that form. What it reduces
    // to goes beside it, as for a `HasField` projection.
    let expected_normalized = projected_type(tcx, mismatch.expected)
        .map(|ty| ty.to_string())
        .filter(|normalized| *normalized != expected);
    Some(Leaf::FieldTypeMismatch(FieldTypeMismatch {
        actual,
        name,
        owner: owner.to_string(),
        expected,
        expected_normalized,
    }))
}

/// The field that an owned `#[implicit]` read names, and the context it reads the field on. A bare
/// owned argument or `#[implicit(CloneField)]` lowers to `ValueGetter<Context, Tag>` on an owned
/// getter over `UseContext`, and `getters` names the owned getters accepted. `None` for any other
/// trait ref.
///
/// Postcondition: `Some((field, context))` only when all of these hold:
/// - `trait_ref`'s trait is `cgp-field`'s `ValueGetter`, and its tag decodes to `field`;
/// - its `Self` is one of `getters`, by name in `cgp-field`, with `cgp-component`'s `UseContext`
///   as its getter. A getter over another getter, such as `UseField`, reads a field that the
///   argument's name may not give;
/// - `context` is the trait ref's `Context` argument.
pub fn owned_read<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    getters: &[&str],
) -> Option<(String, Ty<'tcx>)> {
    if !is_cgp_item(tcx, trait_ref.def_id, VALUE_GETTER_TRAIT, CGP_FIELD_CRATE) {
        return None;
    }
    let ty::Adt(getter, getter_args) = trait_ref.self_ty().kind() else {
        return None;
    };
    if !getters
        .iter()
        .any(|name| is_cgp_item(tcx, getter.did(), name, CGP_FIELD_CRATE))
    {
        return None;
    }
    let ty::Adt(inner, _) = getter_args.type_at(0).kind() else {
        return None;
    };
    if !is_cgp_item(tcx, inner.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE) {
        return None;
    }
    let field = decode_symbol(tcx, trait_ref.args.type_at(2))?;
    Some((field, trait_ref.args.type_at(1)))
}

/// The borrowed form that an implicit argument or a getter's return takes for a field of type `ty`.
pub fn borrow_shape<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> BorrowShape {
    // `String` is a lang item, and `Option` a diagnostic item.
    let is_string = |ty: Ty<'tcx>| matches!(ty.kind(), ty::Adt(adt, _) if tcx.lang_items().string() == Some(adt.did()));
    match ty.kind() {
        _ if is_string(ty) => BorrowShape::Str,
        ty::Adt(adt, args)
            if tcx.is_diagnostic_item(sym::Option, adt.did()) && is_string(args.type_at(0)) =>
        {
            BorrowShape::OptionStr
        }
        _ => BorrowShape::Ref,
    }
}

/// Reads the form off the compiler's type, as [`borrow_shape`] does.
#[cgp_impl(new ReadShapeOfTy)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> BorrowShapeReader {
    fn borrow_shape(&self, ty: Ty) -> BorrowShape {
        borrow_shape(self.tcx(), ty)
    }
}
