//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    CanResolveProjection as _, DefIdTypeProviderComponent, FieldBoundReaderComponent,
    ObligationTypeProviderComponent, ProjectionResolverComponent, SimilarFieldFinderComponent,
    SymbolDecoderComponent, TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_fields::{
    CloneCheckerComponent, CopiedTypeReaderComponent, DeclaredFieldFinderComponent,
    DerefTargetReaderComponent, FieldOwnerFinderComponent, FieldTypeReaderComponent,
    NamedFieldsRecognizerComponent, OwnedReadReaderComponent, RequiredFieldTypeReaderComponent,
    TupleIndexNamerComponent,
};
use cargo_cgp_rustc_fields::{
    AskSolverForClone, CompareDeclaredNames, ReadBuilderTarget, ReadConstraintOfImpl,
    ReadCopyClause, ReadFieldDeclaration, ReadHasFieldBound, ReadOwnedGetter, ReadStructKind,
    ReadTuplePosition, SearchDerefImpls, SearchNamedFields,
};
use cargo_cgp_rustc_solver::NormalizeProjection;
use cargo_cgp_rustc_spine::DecodeSymbolFromTy;
use cargo_cgp_rustc_testing::bound_on;
pub use cargo_cgp_rustc_testing::trait_named;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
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
        CloneCheckerComponent: AskSolverForClone,
        CopiedTypeReaderComponent: ReadCopyClause,
        DeclaredFieldFinderComponent: SearchNamedFields,
        DerefTargetReaderComponent: SearchDerefImpls,
        FieldBoundReaderComponent: ReadHasFieldBound,
        FieldOwnerFinderComponent: ReadBuilderTarget,
        FieldTypeReaderComponent: ReadFieldDeclaration,
        NamedFieldsRecognizerComponent: ReadStructKind,
        OwnedReadReaderComponent: ReadOwnedGetter,
        ProjectionResolverComponent: NormalizeProjection,
        RequiredFieldTypeReaderComponent: ReadConstraintOfImpl,
        SimilarFieldFinderComponent: CompareDeclaredNames,
        SymbolDecoderComponent: DecodeSymbolFromTy,
        TupleIndexNamerComponent: ReadTuplePosition,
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
