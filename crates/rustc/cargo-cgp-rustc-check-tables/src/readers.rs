//! The readers of this crate as one provider.

use cargo_cgp_check_tables::{
    CheckImplFinderComponent, CheckImplReaderComponent, ParameterizedComponentRecognizerComponent,
    PassingParamsListerComponent, RepeatedWiringRecognizerComponent, UnitParamsRecognizerComponent,
    WiredCheckRecognizerComponent,
};
use cgp::prelude::*;

use crate::{
    AskSolverForEntry, CountConsumerGenerics, CountEntriesOfCheck, FindCheckImplBySelfTy,
    MatchProviderImpls, ReadCheckSupertrait, UnifyUnitWithParams,
};

/// Answers the questions that `cargo-cgp-check-tables` defines, each with a reader of this crate.
/// It leaves out `CanReadCheckMacro`, which a stage asks of its own context. A context that joins
/// `DefaultNamespace` wires it at the path `@cargo_cgp.check_tables`.
pub struct CheckTableReaders;

delegate_components! {
    CheckTableReaders {
        CheckImplFinderComponent: FindCheckImplBySelfTy,
        ParameterizedComponentRecognizerComponent: CountConsumerGenerics,
        UnitParamsRecognizerComponent: UnifyUnitWithParams,
        WiredCheckRecognizerComponent: AskSolverForEntry,
        PassingParamsListerComponent: MatchProviderImpls,
        CheckImplReaderComponent: ReadCheckSupertrait,
        RepeatedWiringRecognizerComponent: CountEntriesOfCheck,
    }
}
