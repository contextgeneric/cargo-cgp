//! What the decision on a near miss without a parameter's segment asks of the compiler.

use cargo_cgp_facts::HasTyType;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_wiring::{
    PathRenderer, PathRendererComponent, SegmentComparer, SegmentComparerComponent, WiredSegment,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};

use crate::resolve::query::render_path;

/// Compares the types with their lifetimes erased.
#[cgp_impl(new CompareWithoutLifetimes)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> SegmentComparer {
    fn compare_segments(&self, wired: Ty, missing: Ty) -> WiredSegment {
        let tcx = self.tcx();
        if matches!(wired.kind(), ty::Param(_)) {
            WiredSegment::Generic
        } else if tcx.erase_and_anonymize_regions(wired) == tcx.erase_and_anonymize_regions(missing)
        {
            WiredSegment::Same
        } else {
            WiredSegment::Other
        }
    }
}

/// Spells the path off the compiler's type, as [`render_path`] does.
#[cgp_impl(new SpellPathCons)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> PathRenderer {
    fn render_path(&self, path: Ty) -> Option<String> {
        render_path(self.tcx(), path)
    }
}
