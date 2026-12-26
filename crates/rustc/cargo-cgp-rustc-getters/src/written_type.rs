//! Writing a type as a trait's own signature can.

use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeFoldable as _, TypeFolder, TypeSuperFoldable as _, TypeVisitableExt as _,
};
use rustc_span::{Symbol, kw};

/// `ty`, a type in a trait's signature, with each associated type of `Self` replaced by a parameter
/// that is named as the trait can write it, such as `Self::Request` for
/// `<Self as HasRequestType>::Request`.
///
/// An associated type of a trait with arguments stays, since the short name can stand for several
/// of its instances. One with arguments of its own stays too.
///
/// Precondition: the result is printed and not used as a type.
pub fn written_on_self<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    if !ty.has_aliases() {
        return ty;
    }
    ty.fold_with(&mut WriteOnSelf { tcx })
}

/// The folder of [`written_on_self`].
struct WriteOnSelf<'tcx> {
    tcx: TyCtxt<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for WriteOnSelf<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let ty::Alias(_, alias) = ty.kind()
            && let ty::AliasTyKind::Projection { def_id } = alias.kind
            && let [only] = alias.args.as_slice()
            && let Some(of) = only.as_type()
            && matches!(of.kind(), ty::Param(param) if param.name == kw::SelfUpper)
        {
            let text = format!("Self::{}", self.tcx.item_name(def_id));
            return Ty::new_param(self.tcx, u32::MAX, Symbol::intern(&text));
        }
        ty.super_fold_with(self)
    }
}
