//! The wiring, on the compiler's context, of the facts that the walk alone asks.

use cargo_cgp_walk::{
    FieldAccessRecognizerComponent, ProviderCheckRecognizerComponent,
    TableLookupRecognizerComponent,
};
use cgp::prelude::*;

use crate::resolve::ctx::RustcCx;
use crate::resolve::walk::{RecognizeCheckTraits, RecognizeDelegateComponent, RecognizeHasField};

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        ProviderCheckRecognizerComponent: RecognizeCheckTraits,
        FieldAccessRecognizerComponent: RecognizeHasField,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        TableLookupRecognizerComponent,
        ProviderCheckRecognizerComponent,
        FieldAccessRecognizerComponent,
    }
}
