//! Finding a lifetime in the compiler's type that the text of the type leaves out.

use core::ops::ControlFlow;

use cargo_cgp_facts::{HasTyType, OmittedLifetimeChecker, OmittedLifetimeCheckerComponent};
use cgp::prelude::*;
use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeSuperVisitable as _, TypeVisitable as _, TypeVisitor,
};

/// Stops at the first lifetime that needs a name.
struct FindUnnamedLifetime;

impl<'tcx> TypeVisitor<TyCtxt<'tcx>> for FindUnnamedLifetime {
    type Result = ControlFlow<()>;

    fn visit_ty(&mut self, ty: Ty<'tcx>) -> Self::Result {
        match ty.kind() {
            // The lifetime of the object itself has a default.
            ty::Dynamic(bounds, _) => bounds.visit_with(self),
            _ => ty.super_visit_with(self),
        }
    }

    fn visit_region(&mut self, region: ty::Region<'tcx>) -> Self::Result {
        if region.is_bound() {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    }
}

/// Goes through the parts of the compiler's type.
#[cgp_impl(new FindLifetimeInParts)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> OmittedLifetimeChecker {
    fn omits_lifetime(&self, ty: Ty) -> bool {
        ty.visit_with(&mut FindUnnamedLifetime).is_break()
    }
}
