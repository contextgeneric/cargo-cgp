//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ObligationTypeProviderComponent, TraitRefTypeProviderComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_providers::MisdirectedImplFinderComponent;
use cargo_cgp_rustc_misdirected_impls::{FindMisdirectedImpl, ReadMisdirectedClauses};
use cargo_cgp_rustc_testing::bound_on;
use cargo_cgp_walk::MisdirectedImplReaderComponent;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::def_id::DefId;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
        MisdirectedImplReaderComponent: ReadMisdirectedClauses,
        MisdirectedImplFinderComponent: FindMisdirectedImpl,
    }
}

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        check(ReaderCx { tcx }, ty, subject);
    });
}

/// The obligation that the first of `types` implements the trait `name` for the others.
pub fn clause<'tcx>(
    cx: ReaderCx<'tcx>,
    name: &str,
    types: &[Ty<'tcx>],
) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(bound_on(cx.tcx, name, types.iter().copied())).upcast(cx.tcx)
}
