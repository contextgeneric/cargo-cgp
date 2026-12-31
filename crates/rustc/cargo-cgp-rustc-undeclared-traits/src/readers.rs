//! The readers of this crate as one provider.

use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizerComponent, CallScopeReaderComponent, FixedArgumentReaderComponent,
    HeaderArgumentReaderComponent, HeldTypeRecognizerComponent, ImplParamFinderComponent,
    ReceiverTypeReaderComponent, TraitBoundPrinterComponent, TraitFunctionListerComponent,
};
use cgp::prelude::*;

use crate::{
    FindAmongImplGenerics, PrintTraitRefTrimmed, ReadReceiverBinding, ReadTraitRefArguments,
    ReadTraitsInScope, RecognizeBlanketByImpls, SearchTraitFunctions, SearchTypeArguments,
    UnifyCallWithSignature,
};

/// Answers the questions that `cargo-cgp-undeclared-traits` defines, each with a reader of this
/// crate. A context that joins `DefaultNamespace` wires it at the path
/// `@cargo_cgp.undeclared_traits`.
pub struct UndeclaredTraitReaders;

delegate_components! {
    UndeclaredTraitReaders {
        ReceiverTypeReaderComponent: ReadReceiverBinding,
        ImplParamFinderComponent: FindAmongImplGenerics,
        HeldTypeRecognizerComponent: SearchTypeArguments,
        BlanketTraitRecognizerComponent: RecognizeBlanketByImpls,
        TraitFunctionListerComponent: SearchTraitFunctions,
        CallScopeReaderComponent: ReadTraitsInScope,
        FixedArgumentReaderComponent: UnifyCallWithSignature,
        HeaderArgumentReaderComponent: ReadTraitRefArguments,
        TraitBoundPrinterComponent: PrintTraitRefTrimmed,
    }
}
