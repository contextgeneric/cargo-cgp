//! The cause a bare owned `#[implicit]` read states at `CopyField`'s `ValueGetter` impl.

use cargo_cgp_error_processing::{BorrowShape, CopiedFieldFix, Leaf};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, Upcast as _};
use rustc_span::sym;

use crate::config::{
    CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, COPY_FIELD_TYPE, USE_CONTEXT_TYPE, VALUE_GETTER_TRAIT,
};
use crate::resolve::classify::builder_target;
use crate::resolve::label::render_ty;
use crate::resolve::query::{decode_symbol, holds, is_cgp_item, projected_type};

/// The cause that the obligation `node` states itself, when it is a bare owned `#[implicit]` read
/// of a field whose type is not `Copy`: `CopyField<UseContext>: ValueGetter<Context, Tag>` whose
/// `Value: Copy` clause is among the impl's `failing` clauses. The leaf names the field, and the
/// struct that holds it or the struct a builder builds. `None` for any other obligation.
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
    if !is_cgp_item(tcx, node.def_id, VALUE_GETTER_TRAIT, CGP_FIELD_CRATE) {
        return None;
    }
    let ty::Adt(getter, getter_args) = node.self_ty().kind() else {
        return None;
    };
    if !is_cgp_item(tcx, getter.did(), COPY_FIELD_TYPE, CGP_FIELD_CRATE) {
        return None;
    }
    // A `CopyField` over another getter reads a field that the argument's name may not give.
    let ty::Adt(inner, _) = getter_args.type_at(0).kind() else {
        return None;
    };
    if !is_cgp_item(tcx, inner.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE) {
        return None;
    }
    // The `Copy` clause alone fails: a field the getter cannot read fails its `FieldGetter` clause
    // too, a cause that clause's own walk states.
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
    let field = decode_symbol(tcx, node.args.type_at(2))?;
    let context = node.args.type_at(1);
    let owner = builder_target(tcx, context).unwrap_or(context);
    let clone = tcx.lang_items().clone_trait().is_some_and(|clone| {
        holds(
            tcx,
            ty::Binder::dummy(ty::TraitRef::new(tcx, clone, [field_ty])).upcast(tcx),
        )
    });
    Some(Leaf::CopiedFieldNotCopy {
        field,
        owner: render_ty(tcx, owner),
        field_ty: render_ty(tcx, field_ty),
        fix: CopiedFieldFix {
            borrow: borrow_shape(tcx, field_ty),
            clone,
        },
    })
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
