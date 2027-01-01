//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BoundPartsReaderComponent, CanResolveProjection as _, HoldsCheckerComponent,
    HoldsUnderCheckerComponent, ImplObligationReaderComponent, ProjectionResolverComponent,
    ProviderContextReaderComponent, TraitRefReaderComponent,
};
use cargo_cgp_rustc_handle::{ReadBoundParts, ReadContextArgument, RustcFactTypes};
use cargo_cgp_rustc_solver::{
    AskSolver, AskSolverUnder, CheckProjectionsOfImpl, MatchImplHeader, NormalizeProjection,
    ReadImplSubject, SkipObligationBinder,
};
use cargo_cgp_rustc_testing::bound_on;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_walk::{ImplSubjectRecognizerComponent, ProjectionMismatchFinderComponent};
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
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        BoundPartsReaderComponent: ReadBoundParts,
        ProviderContextReaderComponent: ReadContextArgument,
        HoldsCheckerComponent: AskSolver,
        HoldsUnderCheckerComponent: AskSolverUnder,
        ProjectionResolverComponent: NormalizeProjection,
        ImplObligationReaderComponent: MatchImplHeader,
        ImplSubjectRecognizerComponent: ReadImplSubject,
        TraitRefReaderComponent: SkipObligationBinder,
        ProjectionMismatchFinderComponent: CheckProjectionsOfImpl,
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

/// The trait reference of the trait `name` over `types`, with every lifetime of the trait erased.
/// An associated type among `types` stands for what it resolves to.
pub fn obligation<'tcx>(cx: ReaderCx<'tcx>, name: &str, types: &[Ty<'tcx>]) -> ty::TraitRef<'tcx> {
    let types = types
        .iter()
        .map(|&ty| cx.resolve_projection(ty).unwrap_or(ty));
    bound_on(cx.tcx, name, types)
}

/// The obligation that the first of `types` implements the trait `name` for the others.
pub fn clause<'tcx>(
    cx: ReaderCx<'tcx>,
    name: &str,
    types: &[Ty<'tcx>],
) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(obligation(cx, name, types)).upcast(cx.tcx)
}

/// The order of `count` items, by index, in each way that they can be written one after the other.
pub fn orders(count: usize) -> Vec<Vec<usize>> {
    let Some(last) = count.checked_sub(1) else {
        return vec![Vec::new()];
    };
    let shorter = orders(last);
    let insert = |order: &Vec<usize>, place: usize| {
        let mut order = order.clone();
        order.insert(place, last);
        order
    };
    let longer = shorter
        .iter()
        .flat_map(|order| (0..=last).map(move |place| insert(order, place)));
    longer.collect()
}
