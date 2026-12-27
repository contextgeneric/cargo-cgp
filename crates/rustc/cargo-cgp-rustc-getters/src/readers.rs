//! The readers of this crate as one provider.

use cargo_cgp_getters::{
    CopiedReturnListerComponent, MethodParamListerComponent, ReturnCopyCheckerComponent,
};
use cgp::prelude::*;

use crate::{AskSolverForReturn, ReadCopyCallsFromHir, ReadParamsOfSignature};

/// Answers every question about getters. A context that joins `DefaultNamespace` wires it at the
/// path `@cargo_cgp.getters`.
pub struct GetterReaders;

delegate_components! {
    GetterReaders {
        CopiedReturnListerComponent: ReadCopyCallsFromHir,
        ReturnCopyCheckerComponent: AskSolverForReturn,
        MethodParamListerComponent: ReadParamsOfSignature,
    }
}
