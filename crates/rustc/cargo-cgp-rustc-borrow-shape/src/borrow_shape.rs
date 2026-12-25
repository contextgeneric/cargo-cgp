//! Reading how a type is borrowed in place of a copy.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{BorrowShapeReader, BorrowShapeReaderComponent, HasTyType};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::sym;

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
