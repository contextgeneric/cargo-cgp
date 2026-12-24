//! The wiring, on the compiler's context, of the facts that only a decision on a leaf asks. The
//! context's own module wires those that several domains ask.

use cargo_cgp_providers::{
    BlanketDeadEndRecognizerComponent, DispatchLookupRecognizerComponent,
    OtherArgumentsFinderComponent,
};
use cgp::prelude::*;

use crate::resolve::classify::{
    FindArgumentWithoutImpl, RecognizeDeadEndByOwnImpl, RecognizeTableInParent,
};
use crate::resolve::ctx::RustcCx;

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent: RecognizeDeadEndByOwnImpl,
        DispatchLookupRecognizerComponent: RecognizeTableInParent,
        OtherArgumentsFinderComponent: FindArgumentWithoutImpl,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        BlanketDeadEndRecognizerComponent,
        DispatchLookupRecognizerComponent,
        OtherArgumentsFinderComponent,
    }
}
