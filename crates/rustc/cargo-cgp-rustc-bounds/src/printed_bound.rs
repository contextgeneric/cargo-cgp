//! How a bound reads in a message.

use cargo_cgp_bounds::{BoundPrinter, BoundPrinterComponent};
use cargo_cgp_facts::HasTraitRefType;
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_render::fold_empty_lists;
use cgp::prelude::*;
use rustc_middle::ty;
use rustc_middle::ty::print::PrintTraitRefExt as _;

/// Prints a bound with each empty list as the macro that the program wrote.
#[cgp_impl(new PrintFoldedBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> BoundPrinter {
    fn print_bound(&self, bound: TraitRef) -> String {
        let bound = fold_empty_lists(self.tcx(), bound);
        format!("{}: {}", bound.self_ty(), bound.print_only_trait_path())
    }

    fn print_bound_trait(&self, bound: TraitRef) -> String {
        fold_empty_lists(self.tcx(), bound)
            .print_only_trait_path()
            .to_string()
    }
}
