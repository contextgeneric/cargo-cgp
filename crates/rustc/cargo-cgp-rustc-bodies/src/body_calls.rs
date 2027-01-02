//! The calls at a place, as a fact.

use cargo_cgp_facts::{
    BodyCall, BodyCallLister, BodyCallListerComponent, HasBodyCallTypes, HasCallType, HasDefIdType,
    HasSpanType, WrittenType,
};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, HirId, QPath};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::{CallAt, calls_at};

/// Reads the calls off the bodies in the HIR.
#[cgp_impl(new ReadCallsFromHir)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasCallType.{Call = HirId},
    HasBodyCallTypes.{open BodyCall},
)]
impl<'tcx> BodyCallLister {
    fn body_calls_at(&self, caret: Span) -> Vec<BodyCall> {
        let tcx = self.tcx();
        calls_at(tcx, caret)
            .map(|found| {
                let (call, segment, qualifier) = match found {
                    CallAt::Method { hir_id, segment } => (hir_id, segment, None),
                    CallAt::TypeRelative {
                        hir_id,
                        qself,
                        segment,
                    } => (hir_id, segment, Some(written_type(qself))),
                };
                let owner = tcx.hir_enclosing_body_owner(call);
                BodyCall {
                    call,
                    function: segment.ident.name.to_string(),
                    qualifier,
                    impl_did: impl_of_function(tcx, owner.to_def_id()),
                }
            })
            .collect()
    }
}

/// The trait impl that the function around the body of `owner` is an item of. A closure and an
/// `async` block share the parameters of the function around them, and an item inside it does not.
fn impl_of_function(tcx: TyCtxt<'_>, owner: DefId) -> Option<DefId> {
    let parent = tcx.opt_parent(tcx.typeck_root_def_id(owner))?;
    matches!(tcx.def_kind(parent), DefKind::Impl { of_trait: true }).then_some(parent)
}

/// What `written` names.
pub fn written_type<'tcx>(written: &hir::Ty<'_>) -> WrittenType<RustcFactTypes<'tcx>> {
    let hir::TyKind::Path(QPath::Resolved(_, path)) = written.kind else {
        return WrittenType::<RustcFactTypes<'tcx>>::Other;
    };
    match path.res {
        Res::Def(DefKind::TyParam, param) => WrittenType::<RustcFactTypes<'tcx>>::Param(param),
        Res::Def(..) => WrittenType::<RustcFactTypes<'tcx>>::Definition,
        Res::SelfTyAlias { alias_to, .. } => {
            WrittenType::<RustcFactTypes<'tcx>>::ImplSelf(alias_to)
        }
        _ => WrittenType::<RustcFactTypes<'tcx>>::Other,
    }
}
