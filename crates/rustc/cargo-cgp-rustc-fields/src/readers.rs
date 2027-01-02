//! The readers of this crate as one provider.

use cargo_cgp_fields::{
    CloneCheckerComponent, CopiedTypeReaderComponent, DeclaredFieldFinderComponent,
    DerefTargetReaderComponent, FieldOwnerFinderComponent, FieldTypeReaderComponent,
    NamedFieldsRecognizerComponent, OwnedReadReaderComponent, RequiredAssocTypeReaderComponent,
    RequiredFieldTypeReaderComponent, TupleIndexNamerComponent,
};
use cgp::prelude::*;

use crate::{
    AskSolverForClone, ReadAssocConstraintOfImpl, ReadBuilderTarget, ReadConstraintOfImpl,
    ReadCopyClause, ReadFieldDeclaration, ReadOwnedGetter, ReadStructKind, ReadTuplePosition,
    SearchDerefImpls, SearchNamedFields,
};

/// Answers the questions that `cargo-cgp-fields` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.fields`.
pub struct FieldReaders;

delegate_components! {
    FieldReaders {
        NamedFieldsRecognizerComponent: ReadStructKind,
        DeclaredFieldFinderComponent: SearchNamedFields,
        FieldTypeReaderComponent: ReadFieldDeclaration,
        DerefTargetReaderComponent: SearchDerefImpls,
        FieldOwnerFinderComponent: ReadBuilderTarget,
        TupleIndexNamerComponent: ReadTuplePosition,
        RequiredFieldTypeReaderComponent: ReadConstraintOfImpl,
        RequiredAssocTypeReaderComponent: ReadAssocConstraintOfImpl,
        OwnedReadReaderComponent: ReadOwnedGetter,
        CopiedTypeReaderComponent: ReadCopyClause,
        CloneCheckerComponent: AskSolverForClone,
    }
}
