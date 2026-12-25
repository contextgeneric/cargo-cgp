//! The calls at a place, as a fact.

use cargo_cgp_facts::{
    BodyCall, BodyCallLister, BodyCallListerComponent, HasBodyCallTypes, HasCallType, HasDefIdType,
    HasSpanType, WrittenType,
};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes};
use cargo_cgp_rustc_impls::enclosing_trait_impl;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, HirId, QPath};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::resolve::query::{CallAt, calls_at};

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
                    CallAt::Method {
                        hir_id, segment, ..
                    } => (hir_id, segment, None),
                    CallAt::TypeRelative {
                        hir_id,
                        qself,
                        segment,
                        ..
                    } => (hir_id, segment, Some(written_type(qself))),
                };
                let owner = tcx.hir_enclosing_body_owner(call);
                BodyCall {
                    call,
                    function: segment.ident.name.to_string(),
                    qualifier,
                    impl_did: enclosing_trait_impl(tcx, owner.to_def_id()),
                }
            })
            .collect()
    }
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
