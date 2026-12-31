//! How the compiler's path of a wiring key is spelled.

use cargo_cgp_facts::HasTyType;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_keys::render_path;
use cargo_cgp_wiring::{PathRenderer, PathRendererComponent};
use cgp::prelude::*;
use rustc_middle::ty::Ty;

/// Spells the path off the compiler's type, as [`render_path`] does.
#[cgp_impl(new SpellPathCons)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> PathRenderer {
    fn render_path(&self, path: Ty) -> Option<String> {
        render_path(self.tcx(), path)
    }
}
