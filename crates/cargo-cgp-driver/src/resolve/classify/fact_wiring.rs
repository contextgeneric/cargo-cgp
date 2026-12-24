//! The wiring, on the compiler's context, of the facts whose readers are the leaf classifier's own,
//! or the labels' and the extensible data's that it uses. The context's own module wires those that
//! the `query` layer reads.

use cargo_cgp_facts::{
    BorrowShapeReaderComponent, DataDeriveNamerComponent, DataTraitRecognizerComponent,
    TyRendererComponent,
};
use cargo_cgp_partial::PartialReaderComponent;
use cargo_cgp_providers::{
    BlanketDeadEndRecognizerComponent, DispatchLookupRecognizerComponent,
    OtherArgumentsFinderComponent,
};
use cargo_cgp_wiring::{
    NamespaceJoinReaderComponent, NamespaceLookupReaderComponent, PathRendererComponent,
    RegisteredPathFinderComponent, SegmentComparerComponent,
};
use cgp::prelude::*;

use crate::resolve::classify::{
    CompareWithoutLifetimes, FindArgumentWithoutImpl, ReadBoundOfJoin, ReadLookupOfBound,
    ReadShapeOfTy, RecognizeDeadEndByOwnImpl, RecognizeTableInParent, SearchRegistrations,
    SpellPathCons,
};
use crate::resolve::ctx::RustcCx;
use crate::resolve::data::{LookUpDerive, ReadPresenceMarkers, RecognizeByFieldCrates};
use crate::resolve::label::RenderTyWithMacros;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent: RecognizeDeadEndByOwnImpl,
        DispatchLookupRecognizerComponent: RecognizeTableInParent,
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DataDeriveNamerComponent: LookUpDerive,
        BorrowShapeReaderComponent: ReadShapeOfTy,
        TyRendererComponent: RenderTyWithMacros,
        PartialReaderComponent: ReadPresenceMarkers,
        OtherArgumentsFinderComponent: FindArgumentWithoutImpl,
        PathRendererComponent: SpellPathCons,
        SegmentComparerComponent: CompareWithoutLifetimes,
        NamespaceJoinReaderComponent: ReadBoundOfJoin,
        RegisteredPathFinderComponent: SearchRegistrations,
        NamespaceLookupReaderComponent: ReadLookupOfBound,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent,
        DispatchLookupRecognizerComponent,
        DataTraitRecognizerComponent,
        DataDeriveNamerComponent,
        BorrowShapeReaderComponent,
        TyRendererComponent,
        PartialReaderComponent,
        OtherArgumentsFinderComponent,
        PathRendererComponent,
        SegmentComparerComponent,
        NamespaceJoinReaderComponent,
        RegisteredPathFinderComponent,
        NamespaceLookupReaderComponent,
    }
}
