//! Writing a type whose lifetimes were erased as a bound over every lifetime can.

use cargo_cgp_body_mistakes::{LifetimeNamer, LifetimeNamerComponent};
use cargo_cgp_facts::HasTyType;
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_middle::ty::{
    self, EarlyParamRegion, Region, Ty, TyCtxt, TypeFoldable as _, TypeFolder,
    TypeSuperFoldable as _,
};
use rustc_span::Symbol;

/// Puts a lifetime parameter in place of each erased lifetime.
#[cgp_impl(new NameErasedLifetimes)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> LifetimeNamer {
    fn with_named_lifetimes(&self, source: Ty) -> Option<(Vec<String>, Ty)> {
        let mut folder = NameLifetimes {
            tcx: self.tcx(),
            names: Vec::new(),
        };
        let named = source.fold_with(&mut folder);
        (!folder.names.is_empty()).then_some((folder.names, named))
    }
}

/// The folder of [`NameErasedLifetimes`].
struct NameLifetimes<'tcx> {
    tcx: TyCtxt<'tcx>,
    /// The names that stand in the type so far.
    names: Vec<String>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for NameLifetimes<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        // The lifetime of a trait object is one that a program leaves out.
        if let ty::Dynamic(bounds, region) = ty.kind() {
            return Ty::new_dynamic(self.tcx, bounds.fold_with(self), region);
        }
        ty.super_fold_with(self)
    }

    fn fold_region(&mut self, region: Region<'tcx>) -> Region<'tcx> {
        if !region.is_erased() {
            return region;
        }
        let index = self.names.len();
        let name = lifetime_name(index);
        let param = EarlyParamRegion {
            index: u32::try_from(index).unwrap_or(u32::MAX),
            name: Symbol::intern(&name),
        };
        self.names.push(name);
        Region::new_early_param(self.tcx, param)
    }
}

/// The name of the lifetime at `index`: `'a` to `'z`, and then `'a1` and so on.
fn lifetime_name(index: usize) -> String {
    let letter = char::from(b'a' + u8::try_from(index % 26).unwrap_or(0));
    match index / 26 {
        0 => format!("'{letter}"),
        round => format!("'{letter}{round}"),
    }
}
