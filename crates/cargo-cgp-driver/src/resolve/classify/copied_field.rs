//! Reading an owned `#[implicit]` argument's getter, and what can be done with a field's type.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{
    BorrowShapeReader, BorrowShapeReaderComponent, HasObligationType, HasTraitRefType, HasTyType,
};
use cargo_cgp_fields::{
    CloneChecker, CloneCheckerComponent, CopiedTypeReader, CopiedTypeReaderComponent,
    HasOwnedReadType, OwnedGetter, OwnedRead, OwnedReadReader, OwnedReadReaderComponent,
};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, CLONE_FIELD_TYPE, COPY_FIELD_TYPE, USE_CONTEXT_TYPE,
    VALUE_GETTER_TRAIT,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, Upcast as _};
use rustc_span::sym;

use crate::resolve::query::{holds, projected_type};

/// Recognizes the getter and the getter inside it by their definitions, and reads the obligation's
/// arguments.
#[cgp_impl(new ReadOwnedGetter)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasOwnedReadType.{open OwnedRead},
)]
impl<'tcx> OwnedReadReader {
    fn owned_read(&self, obligation: TraitRef) -> Option<OwnedRead> {
        let tcx = self.tcx();
        if !is_cgp_item(tcx, obligation.def_id, VALUE_GETTER_TRAIT, CGP_FIELD_CRATE) {
            return None;
        }
        let ty::Adt(getter, getter_args) = obligation.self_ty().kind() else {
            return None;
        };
        let is_getter = |name| is_cgp_item(tcx, getter.did(), name, CGP_FIELD_CRATE);
        let getter = if is_getter(COPY_FIELD_TYPE) {
            OwnedGetter::Copy
        } else if is_getter(CLONE_FIELD_TYPE) {
            OwnedGetter::Clone
        } else {
            return None;
        };
        let ty::Adt(inner, _) = getter_args.type_at(0).kind() else {
            return None;
        };
        // `ValueGetter<Context, Tag>`: the arguments are `[Self, Context, Tag]`.
        is_cgp_item(tcx, inner.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE).then(|| OwnedRead {
            getter,
            context: tcx.erase_and_anonymize_regions(obligation.args.type_at(1)),
            tag: obligation.args.type_at(2),
        })
    }
}

/// Reads the type off a bound on the lang item `Copy`. The impl of a getter names the field's type
/// through the `Value` of another getter, which the solver resolves.
#[cgp_impl(new ReadCopyClause)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> CopiedTypeReader {
    fn copied_type(&self, clause: Obligation) -> Option<Ty> {
        let tcx = self.tcx();
        let bound = clause.skip_binder().trait_ref;
        if bound.def_id != tcx.lang_items().copy_trait()? {
            return None;
        }
        let ty = match bound.self_ty().kind() {
            ty::Alias(..) => projected_type(tcx, bound.self_ty())?,
            _ => bound.self_ty(),
        };
        (!ty.has_param() && !ty.has_non_region_infer()).then_some(ty)
    }
}

/// Asks the trait solver for the lang item `Clone`.
#[cgp_impl(new AskSolverForClone)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> CloneChecker {
    fn is_clone(&self, ty: Ty) -> bool {
        let tcx = self.tcx();
        tcx.lang_items().clone_trait().is_some_and(|clone| {
            let bound = ty::TraitRef::new(tcx, clone, [ty]);
            holds(tcx, ty::Binder::dummy(bound).upcast(tcx))
        })
    }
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
