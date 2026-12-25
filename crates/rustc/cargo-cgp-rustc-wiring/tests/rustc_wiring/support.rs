//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    ComponentParamsReaderComponent, DefIdTypeProviderComponent, JoinedDelegateReaderComponent,
    KeyDescriberComponent, PathSplitterComponent, TraitRefTypeProviderComponent,
    TyTypeProviderComponent, TypeNamerComponent, WiringEntryListerComponent,
};
use cargo_cgp_rustc_components::ReadProviderGenerics;
use cargo_cgp_rustc_handle::NameTypeByDefinition;
use cargo_cgp_rustc_keys::DescribeKeyByShortestPath;
use cargo_cgp_rustc_spine::SplitPathCons;
use cargo_cgp_rustc_wiring::{
    CompareWithoutLifetimes, ReadBoundOfJoin, ReadLookupOfBound, SearchRegistrations, SpellPathCons,
};
use cargo_cgp_rustc_wiring_entries::{ListEntriesFromImpls, ResolveForwarding};
use cargo_cgp_wiring::{
    NamespaceJoinReaderComponent, NamespaceLookupReaderComponent, PathRendererComponent,
    RegisteredPathFinderComponent, SegmentComparerComponent,
};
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
        ComponentParamsReaderComponent: ReadProviderGenerics,
        JoinedDelegateReaderComponent: ResolveForwarding,
        KeyDescriberComponent: DescribeKeyByShortestPath,
        NamespaceJoinReaderComponent: ReadBoundOfJoin,
        PathRendererComponent: SpellPathCons,
        PathSplitterComponent: SplitPathCons,
        RegisteredPathFinderComponent: SearchRegistrations,
        SegmentComparerComponent: CompareWithoutLifetimes,
        TypeNamerComponent: NameTypeByDefinition,
        WiringEntryListerComponent: ListEntriesFromImpls,
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        NamespaceLookupReaderComponent: ReadLookupOfBound,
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
