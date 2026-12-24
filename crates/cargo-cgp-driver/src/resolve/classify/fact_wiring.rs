//! The wiring, on the compiler's context, of the facts whose readers are the leaf classifier's own,
//! or the labels' and the extensible data's that it uses. The context's own module wires those that
//! the `query` layer reads.

use cargo_cgp_facts::{
    BorrowShapeReaderComponent, DataDeriveNamerComponent, DataTraitRecognizerComponent,
};
use cargo_cgp_providers::{
    BlanketDeadEndRecognizerComponent, DispatchLookupRecognizerComponent,
    OtherArgumentsFinderComponent,
};
use cgp::prelude::*;

use crate::resolve::classify::{
    FindArgumentWithoutImpl, ReadShapeOfTy, RecognizeDeadEndByOwnImpl, RecognizeTableInParent,
};
use crate::resolve::ctx::RustcCx;
use crate::resolve::data::{LookUpDerive, RecognizeByFieldCrates};

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent: RecognizeDeadEndByOwnImpl,
        DispatchLookupRecognizerComponent: RecognizeTableInParent,
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DataDeriveNamerComponent: LookUpDerive,
        BorrowShapeReaderComponent: ReadShapeOfTy,
        OtherArgumentsFinderComponent: FindArgumentWithoutImpl,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent,
        DispatchLookupRecognizerComponent,
        DataTraitRecognizerComponent,
        DataDeriveNamerComponent,
        BorrowShapeReaderComponent,
        OtherArgumentsFinderComponent,
    }
}
