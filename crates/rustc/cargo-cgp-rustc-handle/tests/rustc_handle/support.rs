//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BoundPartsReaderComponent, DefIdTypeProviderComponent, ObligationBuilderComponent,
    ObligationTypeProviderComponent, OmittedLifetimeCheckerComponent, ParamRecognizerComponent,
    ProviderContextReaderComponent, TraitParamListerComponent, TraitRefTypeProviderComponent,
    TyTypeProviderComponent, TypeNamerComponent, TypeParamNamerComponent,
};
use cargo_cgp_rustc_handle::{
    BindBound, FindLifetimeInParts, NameParamByKind, NameTypeByDefinition, ReadBoundParts,
    ReadContextArgument, ReadTraitGenerics, RecognizeParamByKind,
};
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
        TypeNamerComponent: NameTypeByDefinition,
        ParamRecognizerComponent: RecognizeParamByKind,
        TypeParamNamerComponent: NameParamByKind,
        OmittedLifetimeCheckerComponent: FindLifetimeInParts,
        TraitParamListerComponent: ReadTraitGenerics,
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
        BoundPartsReaderComponent: ReadBoundParts,
        ProviderContextReaderComponent: ReadContextArgument,
        ObligationBuilderComponent: BindBound,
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
